// Copyright (C) 2026 Shirofune Security Co., Ltd.
// SPDX-License-Identifier: RPL-1.5
//
// Unless explicitly acquired and licensed from Licensor under another license, the contents of this
// file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
// allowed by the RPL, and You may not copy or use this file in either source code or executable
// form, except in compliance with the terms and conditions of the RPL.
//
// All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
// OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
// INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
// PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
// and limitations under the RPL.

// Makes the dirty BITS queue database fixture with Windows' own ESE (esent.dll).
//
// Attaches a cleanly shut down qmgr.db to a new ESE instance (base name "edb", logging on,
// circular logging off), applies the operations listed in a text file (insert, replace or delete
// rows of the Jobs and Files tables, in transactions of two sessions), then kills its own process
// with TerminateProcess: the database is left in Dirty Shutdown state with its logs and checkpoint.
//
// Build (Windows, .NET Framework 4.x):
//   csc /nologo /optimize+ /platform:anycpu /out:BitsDirtyGen.exe BitsDirtyGen.cs
// Usage:
//   BitsDirtyGen.exe <directory holding qmgr.db> <ops.txt> <blob directory>
// ops.txt lines: "begin A|B", "commit A|B", "insert|replace <table> <id hex> <blob file>",
// "delete <table> <id hex>", "kill".

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;

static class BitsDirtyGen
{
    [StructLayout(LayoutKind.Sequential)]
    struct JET_COLUMNDEF
    {
        public uint cbStruct, columnid, coltyp;
        public ushort wCountry, langid, cp, wCollate;
        public uint cbMax, grbit;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct JET_SETINFO { public uint cbStruct, ibLongValue, itagSequence; }

    [StructLayout(LayoutKind.Sequential)]
    struct LUID { public uint Lo; public int Hi; }

    [StructLayout(LayoutKind.Sequential)]
    struct TOKEN_PRIVILEGES { public uint Count; public LUID Luid; public uint Attr; }

    const string D = "esent.dll";
    [DllImport(D, CharSet = CharSet.Unicode)] static extern int JetSetSystemParameterW(ref IntPtr inst, IntPtr sesid, uint paramid, IntPtr lParam, string sz);
    [DllImport(D, CharSet = CharSet.Unicode)] static extern int JetCreateInstance2W(out IntPtr inst, string name, string display, uint grbit);
    [DllImport(D)] static extern int JetInit(ref IntPtr inst);
    [DllImport(D, CharSet = CharSet.Unicode)] static extern int JetBeginSessionW(IntPtr inst, out IntPtr sesid, string user, string pwd);
    [DllImport(D, CharSet = CharSet.Unicode)] static extern int JetAttachDatabase2W(IntPtr sesid, string file, uint cpgMax, uint grbit);
    [DllImport(D, CharSet = CharSet.Unicode)] static extern int JetOpenDatabaseW(IntPtr sesid, string file, string connect, out uint dbid, uint grbit);
    [DllImport(D, CharSet = CharSet.Unicode)] static extern int JetOpenTableW(IntPtr sesid, uint dbid, string name, IntPtr pv, uint cb, uint grbit, out IntPtr tableid);
    [DllImport(D, CharSet = CharSet.Unicode)] static extern int JetGetTableColumnInfoW(IntPtr sesid, IntPtr tableid, string column, ref JET_COLUMNDEF def, uint cb, uint infoLevel);
    [DllImport(D)] static extern int JetBeginTransaction(IntPtr sesid);
    [DllImport(D)] static extern int JetCommitTransaction(IntPtr sesid, uint grbit);
    [DllImport(D)] static extern int JetPrepareUpdate(IntPtr sesid, IntPtr tableid, uint prep);
    [DllImport(D)] static extern int JetSetColumn(IntPtr sesid, IntPtr tableid, uint columnid, byte[] pv, uint cb, uint grbit, ref JET_SETINFO si);
    [DllImport(D)] static extern int JetUpdate(IntPtr sesid, IntPtr tableid, IntPtr pvBookmark, uint cb, IntPtr pcbActual);
    [DllImport(D)] static extern int JetDelete(IntPtr sesid, IntPtr tableid);
    [DllImport(D)] static extern int JetMakeKey(IntPtr sesid, IntPtr tableid, byte[] pv, uint cb, uint grbit);
    [DllImport(D)] static extern int JetSeek(IntPtr sesid, IntPtr tableid, uint grbit);
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);
    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool LookupPrivilegeValueW(string system, string name, out LUID luid);
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool AdjustTokenPrivileges(IntPtr token, bool disableAll, ref TOKEN_PRIVILEGES state, uint len, IntPtr prev, IntPtr retLen);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();

    static void Chk(int err, string what)
    {
        if (err < 0) throw new Exception(what + " failed with JET error " + err);
    }

    static void SetP(IntPtr inst, uint id, long val, string s)
    {
        IntPtr i = inst;
        Chk(JetSetSystemParameterW(ref i, IntPtr.Zero, id, new IntPtr(val), s), "JetSetSystemParameter(" + id + ")");
    }

    // Without SeManageVolumePrivilege ESE cannot extend files with SetFileValidData, so the parts
    // it has not written yet are zero-filled rather than old disk content.
    static void DropManageVolume()
    {
        IntPtr token;
        LUID luid;
        if (!OpenProcessToken(GetCurrentProcess(), 0x28, out token)) throw new Exception("OpenProcessToken");
        if (!LookupPrivilegeValueW(null, "SeManageVolumePrivilege", out luid)) throw new Exception("LookupPrivilegeValue");
        TOKEN_PRIVILEGES tp = new TOKEN_PRIVILEGES();
        tp.Count = 1;
        tp.Luid = luid;
        tp.Attr = 4; // SE_PRIVILEGE_REMOVED
        AdjustTokenPrivileges(token, false, ref tp, 0, IntPtr.Zero, IntPtr.Zero);
    }

    static byte[] Hex(string h)
    {
        byte[] b = new byte[h.Length / 2];
        for (int i = 0; i < b.Length; i++) b[i] = Convert.ToByte(h.Substring(2 * i, 2), 16);
        return b;
    }

    class Session
    {
        public IntPtr Id;
        public uint Dbid;
        public Dictionary<string, IntPtr> Tables = new Dictionary<string, IntPtr>();
    }

    static int Main(string[] args)
    {
        string dir = Path.GetFullPath(args[0]).TrimEnd('\\') + "\\";
        string[] ops = File.ReadAllLines(args[1]);
        string blobs = Path.GetFullPath(args[2]);
        string db = dir + "qmgr.db";
        DropManageVolume();

        SetP(IntPtr.Zero, 64, 16384, null);      // JET_paramDatabasePageSize: qmgr.db's
        SetP(IntPtr.Zero, 60, 16, null);         // JET_paramCacheSizeMin (pages)
        SetP(IntPtr.Zero, 23, 24, null);         // JET_paramCacheSizeMax (pages): small, so pages are flushed
        IntPtr inst;
        Chk(JetCreateInstance2W(out inst, "bits-dirty", "bits-dirty", 0), "JetCreateInstance2");
        SetP(inst, 0, 0, dir);                   // JET_paramSystemPath
        SetP(inst, 2, 0, dir);                   // JET_paramLogFilePath
        SetP(inst, 1, 0, dir + "tmp\\");         // JET_paramTempPath
        SetP(inst, 3, 0, "edb");                 // JET_paramBaseName
        SetP(inst, 11, 128, null);               // JET_paramLogFileSize (KB): several generations
        SetP(inst, 17, 0, null);                 // JET_paramCircularLog off
        SetP(inst, 34, 0, "On");                 // JET_paramRecovery
        SetP(inst, 50, 1, null);                 // JET_paramNoInformationEvent
        SetP(inst, 24, 64 * 1024, null);         // JET_paramCheckpointDepthMax (bytes)
        SetP(inst, 10, 0, null);                 // JET_paramMaxTemporaryTables: no temporary database
        Chk(JetInit(ref inst), "JetInit");

        Dictionary<string, Session> sessions = new Dictionary<string, Session>();
        foreach (string name in new[] { "A", "B" })
        {
            Session s = new Session();
            Chk(JetBeginSessionW(inst, out s.Id, null, null), "JetBeginSession");
            if (name == "A") Chk(JetAttachDatabase2W(s.Id, db, 0, 0), "JetAttachDatabase2");
            Chk(JetOpenDatabaseW(s.Id, db, null, out s.Dbid, 0), "JetOpenDatabase");
            foreach (string t in new[] { "Jobs", "Files" })
            {
                IntPtr tid;
                Chk(JetOpenTableW(s.Id, s.Dbid, t, IntPtr.Zero, 0, 0, out tid), "JetOpenTable " + t);
                s.Tables[t] = tid;
            }
            sessions[name] = s;
        }
        Dictionary<string, uint> columns = new Dictionary<string, uint>();
        foreach (string t in new[] { "Jobs", "Files" })
        {
            foreach (string c in new[] { "Id", "Blob" })
            {
                JET_COLUMNDEF def = new JET_COLUMNDEF();
                def.cbStruct = (uint)Marshal.SizeOf(typeof(JET_COLUMNDEF));
                Chk(JetGetTableColumnInfoW(sessions["A"].Id, sessions["A"].Tables[t], c, ref def, def.cbStruct, 0), "JetGetTableColumnInfo " + c);
                columns[t + "." + c] = def.columnid;
            }
        }

        Session cur = sessions["A"];
        foreach (string line in ops)
        {
            string[] f = line.Trim().Split(' ');
            if (f.Length == 0 || f[0] == "") continue;
            Console.WriteLine(line);
            switch (f[0])
            {
                case "begin":
                    cur = sessions[f[1]];
                    Chk(JetBeginTransaction(cur.Id), "JetBeginTransaction");
                    break;
                case "commit":
                    cur = sessions[f[1]];
                    Chk(JetCommitTransaction(cur.Id, 0), "JetCommitTransaction"); // synchronous: in the log on disk
                    break;
                case "insert":
                case "replace":
                case "delete":
                {
                    IntPtr tid = cur.Tables[f[1]];
                    byte[] key = Hex(f[2]);
                    JET_SETINFO si = new JET_SETINFO();
                    si.cbStruct = (uint)Marshal.SizeOf(typeof(JET_SETINFO));
                    si.itagSequence = 1; // the column's one value (0 would add another)
                    if (f[0] != "insert")
                    {
                        Chk(JetMakeKey(cur.Id, tid, key, (uint)key.Length, 1 /*JET_bitNewKey*/), "JetMakeKey");
                        Chk(JetSeek(cur.Id, tid, 1 /*JET_bitSeekEQ*/), "JetSeek " + f[2]);
                    }
                    if (f[0] == "delete")
                    {
                        Chk(JetDelete(cur.Id, tid), "JetDelete");
                        break;
                    }
                    byte[] blob = File.ReadAllBytes(Path.Combine(blobs, f[3]));
                    Chk(JetPrepareUpdate(cur.Id, tid, f[0] == "insert" ? 0u /*JET_prepInsert*/ : 2u /*JET_prepReplace*/), "JetPrepareUpdate");
                    if (f[0] == "insert")
                        Chk(JetSetColumn(cur.Id, tid, columns[f[1] + ".Id"], key, (uint)key.Length, 0, ref si), "JetSetColumn Id");
                    Chk(JetSetColumn(cur.Id, tid, columns[f[1] + ".Blob"], blob, (uint)blob.Length, 0, ref si), "JetSetColumn Blob");
                    Chk(JetUpdate(cur.Id, tid, IntPtr.Zero, 0, IntPtr.Zero), "JetUpdate");
                    break;
                }
                case "kill":
                    Console.Out.Flush();
                    Process.GetCurrentProcess().Kill(); // TerminateProcess: no JetTerm, no detach
                    break;
                default:
                    throw new Exception("unknown operation: " + line);
            }
        }
        return 1;
    }
}
