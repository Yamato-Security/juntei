// Copyright (C) 2026 Shirofune Security Co., Ltd.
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

// Writes the synthetic AD CS database of test_files/certlog/synthetic with Windows' own ESE
// (esent.dll), through the documented JET API: the tables, columns and indexes rows.txt lists (those
// of a Windows Server 2019 CA database), then phase 1's rows and a clean shutdown (JetTerm), then,
// attached again, phase 2's rows, and TerminateProcess on itself: the database is left in Dirty
// Shutdown state with phase 2 only in the transaction logs. Rows that refer to a request get the
// RequestID ESE's autoincrement gave it, which may differ from the planned one in rows.txt.
//
// Build (Windows, .NET Framework 4.x, C# 5):
//   csc /nologo /optimize+ /platform:x64 /out:CertLogGen.exe CertLogGen.cs
// Usage:
//   CertLogGen.exe <rows.txt> <dirty-dir> <temp-dir>

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;

namespace CertLogGen
{
    [StructLayout(LayoutKind.Sequential)]
    public struct JET_COLUMNDEF
    {
        public uint cbStruct;
        public uint columnid;
        public uint coltyp;
        public ushort wCountry;
        public ushort langid;
        public ushort cp;
        public ushort wCollate;
        public uint cbMax;
        public uint grbit;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct JET_SETINFO
    {
        public uint cbStruct;
        public uint ibLongValue;
        public uint itagSequence;
    }

    static class N
    {
        const string D = "esent.dll";
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetSetSystemParameterW(ref IntPtr inst, IntPtr sesid, uint paramid, IntPtr lParam, string sz);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetCreateInstance2W(out IntPtr inst, string name, string display, uint grbit);
        [DllImport(D)] public static extern int JetInit(ref IntPtr inst);
        [DllImport(D)] public static extern int JetTerm2(IntPtr inst, uint grbit);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetBeginSessionW(IntPtr inst, out IntPtr sesid, string user, string pwd);
        [DllImport(D)] public static extern int JetEndSession(IntPtr sesid, uint grbit);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetCreateDatabase2W(IntPtr sesid, string file, uint cpgMax, out uint dbid, uint grbit);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetAttachDatabase2W(IntPtr sesid, string file, uint cpgMax, uint grbit);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetOpenDatabaseW(IntPtr sesid, string file, string connect, out uint dbid, uint grbit);
        [DllImport(D)] public static extern int JetCloseDatabase(IntPtr sesid, uint dbid, uint grbit);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetCreateTableW(IntPtr sesid, uint dbid, string name, uint pages, uint density, out IntPtr tableid);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetAddColumnW(IntPtr sesid, IntPtr tableid, string name, ref JET_COLUMNDEF def, byte[] pvDefault, uint cbDefault, out uint columnid);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetCreateIndexW(IntPtr sesid, IntPtr tableid, string name, uint grbit, string key, uint cbKey, uint density);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetOpenTableW(IntPtr sesid, uint dbid, string name, IntPtr pv, uint cb, uint grbit, out IntPtr tableid);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetGetTableColumnInfoW(IntPtr sesid, IntPtr tableid, string column, ref JET_COLUMNDEF def, uint cb, uint infoLevel);
        [DllImport(D)] public static extern int JetCloseTable(IntPtr sesid, IntPtr tableid);
        [DllImport(D)] public static extern int JetBeginTransaction(IntPtr sesid);
        [DllImport(D)] public static extern int JetCommitTransaction(IntPtr sesid, uint grbit);
        [DllImport(D)] public static extern int JetPrepareUpdate(IntPtr sesid, IntPtr tableid, uint prep);
        [DllImport(D)] public static extern int JetSetColumn(IntPtr sesid, IntPtr tableid, uint columnid, byte[] pv, uint cb, uint grbit, ref JET_SETINFO si);
        [DllImport(D)] public static extern int JetRetrieveColumn(IntPtr sesid, IntPtr tableid, uint columnid, byte[] pv, uint cbData, out uint cbActual, uint grbit, IntPtr pretinfo);
        [DllImport(D)] public static extern int JetUpdate(IntPtr sesid, IntPtr tableid, IntPtr pvBookmark, uint cb, IntPtr pcbActual);
        [DllImport(D)] public static extern int JetMakeKey(IntPtr sesid, IntPtr tableid, byte[] pv, uint cb, uint grbit);
        [DllImport(D)] public static extern int JetSeek(IntPtr sesid, IntPtr tableid, uint grbit);
        [DllImport(D, CharSet = CharSet.Unicode)] public static extern int JetSetCurrentIndex2W(IntPtr sesid, IntPtr tableid, string index, uint grbit);
    }

    class Column { public string Name; public uint Coltyp, CbMax, Cp, Flags, Id; }
    class Index { public string Name, Kind; public string[] Keys; }
    class Table { public string Name; public List<Column> Columns = new List<Column>(); public List<Index> Indexes = new List<Index>(); }
    class Op { public int Phase; public string Kind, Table; public int Id, Planned; public List<KeyValuePair<string, byte[]>> Values = new List<KeyValuePair<string, byte[]>>(); }

    static class Program
    {
        static void Chk(int err, string what)
        {
            if (err < 0) throw new Exception(what + " failed with JET error " + err);
        }

        static void SetP(IntPtr inst, uint id, long val, string s)
        {
            IntPtr i = inst;
            Chk(N.JetSetSystemParameterW(ref i, IntPtr.Zero, id, new IntPtr(val), s), "JetSetSystemParameter(" + id + ")");
        }

        static byte[] Hex(string s)
        {
            if (s == "-") return new byte[0];
            byte[] b = new byte[s.Length / 2];
            for (int i = 0; i < b.Length; i++) b[i] = Convert.ToByte(s.Substring(2 * i, 2), 16);
            return b;
        }

        static IntPtr OpenInstance(string dir, string temp)
        {
            IntPtr inst;
            Chk(N.JetCreateInstance2W(out inst, "certlog", "certlog", 0), "JetCreateInstance2");
            SetP(inst, 0, 0, dir);           // JET_paramSystemPath
            SetP(inst, 2, 0, dir);           // JET_paramLogFilePath
            SetP(inst, 1, 0, temp);          // JET_paramTempPath
            SetP(inst, 3, 0, "edb");         // JET_paramBaseName (the CA's)
            SetP(inst, 11, 128, null);       // JET_paramLogFileSize (KB)
            SetP(inst, 17, 0, null);         // JET_paramCircularLog off
            SetP(inst, 34, 0, "On");         // JET_paramRecovery
            SetP(inst, 50, 1, null);         // JET_paramNoInformationEvent
            SetP(inst, 24, 64L << 20, null); // JET_paramCheckpointDepthMax: keep phase 2 in the cache
            SetP(inst, 10, 0, null);         // JET_paramMaxTemporaryTables: no temporary database
            Chk(N.JetInit(ref inst), "JetInit");
            return inst;
        }

        // Planned request ID (rows.txt) -> the ID ESE's autoincrement gave the Requests row. ESE can
        // skip values (it skipped one after the restart before phase 2), so the rows that refer to a
        // request use the real ID.
        static Dictionary<int, int> Ids = new Dictionary<int, int>();

        static int Real(int planned)
        {
            int id;
            return Ids.TryGetValue(planned, out id) ? id : planned;
        }

        static void Apply(IntPtr ses, uint dbid, Dictionary<string, Table> tables, Op op, Dictionary<string, IntPtr> open)
        {
            Table t = tables[op.Table];
            IntPtr tid;
            if (!open.TryGetValue(t.Name, out tid))
            {
                Chk(N.JetOpenTableW(ses, dbid, t.Name, IntPtr.Zero, 0, 0, out tid), "JetOpenTable " + t.Name);
                open[t.Name] = tid;
            }
            Chk(N.JetBeginTransaction(ses), "JetBeginTransaction");
            if (op.Kind == "UPDATE")
            {
                Chk(N.JetSetCurrentIndex2W(ses, tid, null, 0), "JetSetCurrentIndex2 primary");
                Chk(N.JetMakeKey(ses, tid, BitConverter.GetBytes(Real(op.Id)), 4, 1 /*JET_bitNewKey*/), "JetMakeKey");
                Chk(N.JetSeek(ses, tid, 1 /*JET_bitSeekEQ*/), "JetSeek " + t.Name + " " + op.Id);
                Chk(N.JetPrepareUpdate(ses, tid, 2 /*JET_prepReplace*/), "JetPrepareUpdate replace");
            }
            else
            {
                Chk(N.JetPrepareUpdate(ses, tid, 0 /*JET_prepInsert*/), "JetPrepareUpdate insert");
                if (op.Planned != 0)
                {
                    Column idc = t.Columns.Find(x => x.Name == "RequestID");
                    byte[] buf = new byte[4];
                    uint act;
                    Chk(N.JetRetrieveColumn(ses, tid, idc.Id, buf, 4, out act, 1 /*JET_bitRetrieveCopy*/, IntPtr.Zero), "JetRetrieveColumn RequestID");
                    Ids[op.Planned] = BitConverter.ToInt32(buf, 0);
                    if (Ids[op.Planned] != op.Planned) Console.WriteLine("request " + op.Planned + " got RequestID " + Ids[op.Planned]);
                }
            }
            foreach (var kv in op.Values)
            {
                Column c = t.Columns.Find(x => x.Name == kv.Key);
                byte[] v = kv.Value;
                if (c.Name == "RequestID" && v.Length == 4) v = BitConverter.GetBytes(Real(BitConverter.ToInt32(v, 0)));
                JET_SETINFO si = new JET_SETINFO();
                si.cbStruct = (uint)Marshal.SizeOf(typeof(JET_SETINFO));
                // An update replaces a tagged column's value (sequence 1); sequence 0 would add a
                // second value, as for a multi-valued column.
                if (op.Kind == "UPDATE") si.itagSequence = 1;
                uint grbit = v.Length == 0 ? 0x20u /*JET_bitSetZeroLength*/ : 0u;
                Chk(N.JetSetColumn(ses, tid, c.Id, v, (uint)v.Length, grbit, ref si), "JetSetColumn " + t.Name + "." + c.Name);
            }
            Chk(N.JetUpdate(ses, tid, IntPtr.Zero, 0, IntPtr.Zero), "JetUpdate " + t.Name);
            Chk(N.JetCommitTransaction(ses, 0), "JetCommitTransaction");
        }

        static int Main(string[] args)
        {
            string rowsPath = args[0];
            string dir = args[1].TrimEnd('\\') + "\\";
            string temp = args[2].TrimEnd('\\') + "\\";
            Directory.CreateDirectory(dir);
            Directory.CreateDirectory(temp);
            string db = dir + "EXAMPLE-CA.edb";

            var tables = new Dictionary<string, Table>();
            var order = new List<Table>();
            var ops = new List<Op>();
            Table cur = null;
            Op op = null;
            int phase = 1;
            foreach (string line in File.ReadAllLines(rowsPath))
            {
                string[] p = line.Split(' ');
                switch (p[0])
                {
                    case "TABLE": cur = new Table { Name = p[1] }; tables[p[1]] = cur; order.Add(cur); break;
                    case "COLUMN":
                        cur.Columns.Add(new Column { Name = p[1], Coltyp = uint.Parse(p[2]), CbMax = uint.Parse(p[3]), Cp = uint.Parse(p[4]), Flags = uint.Parse(p[5]) });
                        break;
                    case "INDEX": cur.Indexes.Add(new Index { Name = p[1], Kind = p[2], Keys = p[3].Split(',') }); break;
                    case "PHASE": phase = int.Parse(p[1]); break;
                    case "INSERT": op = new Op { Phase = phase, Kind = "INSERT", Table = p[1], Planned = p.Length > 2 ? int.Parse(p[2]) : 0 }; break;
                    case "UPDATE": op = new Op { Phase = phase, Kind = "UPDATE", Table = p[1], Id = int.Parse(p[2]) }; break;
                    case "SET": op.Values.Add(new KeyValuePair<string, byte[]>(p[1], Hex(p[2]))); break;
                    case "END": ops.Add(op); op = null; break;
                    default: throw new Exception("bad line: " + line);
                }
            }

            // The CA database's 4 KB pages (a process-wide parameter).
            IntPtr none = IntPtr.Zero;
            Chk(N.JetSetSystemParameterW(ref none, IntPtr.Zero, 64 /*JET_paramDatabasePageSize*/, new IntPtr(4096), null), "page size");

            // Phase 1: create, fill, shut down cleanly.
            IntPtr inst = OpenInstance(dir, temp);
            IntPtr ses;
            uint dbid;
            Chk(N.JetBeginSessionW(inst, out ses, null, null), "JetBeginSession");
            Chk(N.JetCreateDatabase2W(ses, db, 0, out dbid, 0), "JetCreateDatabase2");
            foreach (Table t in order)
            {
                IntPtr tid;
                Chk(N.JetCreateTableW(ses, dbid, t.Name, 4, 80, out tid), "JetCreateTable " + t.Name);
                foreach (Column c in t.Columns)
                {
                    JET_COLUMNDEF def = new JET_COLUMNDEF();
                    def.cbStruct = (uint)Marshal.SizeOf(typeof(JET_COLUMNDEF));
                    def.coltyp = c.Coltyp;
                    def.cp = (ushort)c.Cp;
                    def.cbMax = c.CbMax;
                    uint grbit = 0;
                    if (c.Coltyp == 4 || c.Coltyp == 8) grbit |= 0x1;         // JET_bitColumnFixed
                    if (c.Coltyp == 11 || c.Coltyp == 12) grbit |= 0x2;       // JET_bitColumnTagged
                    if ((c.Flags & 0x4) != 0) grbit |= 0x10;                  // JET_bitColumnAutoincrement
                    if ((c.Flags & 0x1000) != 0) grbit |= 0x80000;            // JET_bitColumnCompressed
                    def.grbit = grbit;
                    Chk(N.JetAddColumnW(ses, tid, c.Name, ref def, null, 0, out c.Id), "JetAddColumn " + t.Name + "." + c.Name);
                }
                foreach (Index i in t.Indexes)
                {
                    string key = "";
                    foreach (string k in i.Keys) key += "+" + k + "\0";
                    key += "\0";
                    uint grbit = i.Kind == "primary" ? 0x3u /*JET_bitIndexPrimary | JET_bitIndexUnique*/ : 0u;
                    Chk(N.JetCreateIndexW(ses, tid, i.Name, grbit, key, (uint)(key.Length * 2), 80), "JetCreateIndex " + t.Name + "." + i.Name);
                }
                Chk(N.JetCloseTable(ses, tid), "JetCloseTable");
            }
            var open = new Dictionary<string, IntPtr>();
            foreach (Op o in ops) if (o.Phase == 1) Apply(ses, dbid, tables, o, open);
            foreach (var kv in open) Chk(N.JetCloseTable(ses, kv.Value), "JetCloseTable");
            Chk(N.JetCloseDatabase(ses, dbid, 0), "JetCloseDatabase");
            Chk(N.JetEndSession(ses, 0), "JetEndSession");
            Chk(N.JetTerm2(inst, 1 /*JET_bitTermComplete*/), "JetTerm2");
            Console.WriteLine("phase 1 written and shut down cleanly");

            // Phase 2: attach again, write, and die without detaching.
            inst = OpenInstance(dir, temp);
            Chk(N.JetBeginSessionW(inst, out ses, null, null), "JetBeginSession");
            Chk(N.JetAttachDatabase2W(ses, db, 0, 0), "JetAttachDatabase2");
            Chk(N.JetOpenDatabaseW(ses, db, null, out dbid, 0), "JetOpenDatabase");
            foreach (Table t in order)
            {
                IntPtr tid;
                Chk(N.JetOpenTableW(ses, dbid, t.Name, IntPtr.Zero, 0, 0, out tid), "JetOpenTable " + t.Name);
                foreach (Column c in t.Columns)
                {
                    JET_COLUMNDEF def = new JET_COLUMNDEF();
                    uint cb = (uint)Marshal.SizeOf(typeof(JET_COLUMNDEF));
                    def.cbStruct = cb;
                    Chk(N.JetGetTableColumnInfoW(ses, tid, c.Name, ref def, cb, 0), "JetGetTableColumnInfo " + c.Name);
                    c.Id = def.columnid;
                }
                open[t.Name] = tid;
            }
            int n = 0;
            foreach (Op o in ops) if (o.Phase == 2) { Apply(ses, dbid, tables, o, open); n++; }
            Console.WriteLine("phase 2: " + n + " committed operations; terminating");
            Console.Out.Flush();
            Process.GetCurrentProcess().Kill();
            return 0;
        }
    }
}
