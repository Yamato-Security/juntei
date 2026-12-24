#!/usr/bin/env python3
"""Write the synthetic Task Scheduler 1.0 .job files in test_files/scheduled_tasks/synthetic_jobs/.

Run from any directory: python3 make_synthetic_jobs.py. The same bytes are written on every run.
The layout follows Microsoft's [MS-TSCH] section 2.4 (.JOB File Format). Every name, path and
account is invented (host01, analyst).
"""

import struct
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent / "synthetic_jobs"
TASKS = ROOT / "C" / "Windows" / "Tasks"
SYSTEM32_TASKS = ROOT / "C" / "Windows" / "System32" / "Tasks"

# Product versions of Windows Vista and later (MS-TSCH appendix note 11).
VISTA, WIN7, WIN8, WIN81, WIN10 = 0x0600, 0x0601, 0x0602, 0x0603, 0x0A00
# Priority classes (section 2.4.1).
NORMAL, IDLE, HIGH, REALTIME = 0x20, 0x40, 0x80, 0x100
# Status and exit codes (SCHED_S_* and SCHED_E_* HRESULTs).
READY, RUNNING, DISABLED_STATUS, HAS_NOT_RUN, TERMINATED = (
    0x00041300, 0x00041301, 0x00041302, 0x00041303, 0x00041306,
)
# Task flags (section 2.3.7).
INTERACTIVE = 0x1
DELETE_WHEN_DONE = 0x2
DISABLED = 0x4
START_ONLY_IF_IDLE = 0x10
KILL_ON_IDLE_END = 0x20
DONT_START_IF_ON_BATTERIES = 0x40
KILL_IF_GOING_ON_BATTERIES = 0x80
RUN_ONLY_IF_DOCKED = 0x100
HIDDEN = 0x200
RUN_IF_CONNECTED_TO_INTERNET = 0x400
RESTART_ON_IDLE_RESUME = 0x800
SYSTEM_REQUIRED = 0x1000
RUN_ONLY_IF_LOGGED_ON = 0x2000
APPLICATION_NAME = 0x01000000
# Trigger types and flags (section 2.4.2.11).
ONCE, DAILY, WEEKLY, MONTHLYDATE, MONTHLYDOW, ON_IDLE, AT_SYSTEMSTART, AT_LOGON = range(8)
HAS_END_DATE, KILL_AT_DURATION_END, TRIGGER_DISABLED = 0x1, 0x2, 0x4
SUNDAY, MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY, SATURDAY = (1 << i for i in range(7))
JANUARY, MARCH, JULY, SEPTEMBER = 0x1, 0x4, 0x40, 0x100
ALL_MONTHS = 0xFFF


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def utf16(text):
    """UTF-16LE with a byte order mark and CRLF line ends, as Windows writes task XML."""
    return b"\xff\xfe" + text.replace("\n", "\r\n").encode("utf-16-le")


def ustr(text):
    """A specially formatted Unicode string: a character count with the NUL, then UTF-16LE."""
    if text is None:
        return struct.pack("<H", 0)
    data = (text + "\0").encode("utf-16-le")
    return struct.pack("<H", len(data) // 2) + data


def systemtime(year=0, month=0, weekday=0, day=0, hour=0, minute=0, second=0, ms=0):
    return (year, month, weekday, day, hour, minute, second, ms)


def trigger(kind, begin, start=(0, 0), end=(0, 0, 0), duration=0, interval=0, flags=0,
            specific=(0, 0, 0), size=48, reserved1=0, padding=0, reserved2=0, reserved3=0):
    data = struct.pack(
        "<HH3H3H2HIIII3HHHH", size, reserved1, *begin, *end, *start, duration, interval,
        flags, kind, *specific, padding, reserved2, reserved3,
    )
    assert len(data) == 48
    return data


def signature():
    return struct.pack("<HH", 1, 1) + bytes(range(64))


def job(*, product=WIN7, file_version=1, job_uuid, retry_count=0, retry_interval=0,
        idle_deadline=60, idle_wait=10, priority=NORMAL, max_run_time=259_200_000, exit_code=0,
        status=READY, flags=APPLICATION_NAME, last_run=systemtime(), instances=0, app,
        params=None, workdir=None, author=None, comment=None, user_data=b"",
        reserved=struct.pack("<II", 0, 0), triggers=(), trigger_count=None, tail=b"",
        app_offset=None, trigger_offset=None, gap=b"", raw_strings=None):
    """A .job file. `gap` goes between the running instance count and the strings, and
    `raw_strings` replaces the five strings, for the damaged files."""
    variable = struct.pack("<H", instances) + gap
    strings = raw_strings if raw_strings is not None else (
        ustr(app) + ustr(params) + ustr(workdir) + ustr(author) + ustr(comment)
    )
    user = struct.pack("<H", len(user_data)) + user_data
    reserved_data = struct.pack("<H", len(reserved)) + reserved
    at_triggers = 68 + len(variable) + len(strings) + len(user) + len(reserved_data)
    count = len(triggers) if trigger_count is None else trigger_count
    fixed = struct.pack(
        "<HH16sHHHHHHIIIII8H",
        product, file_version, uuid.UUID(job_uuid).bytes_le,
        70 + len(gap) if app_offset is None else app_offset,
        at_triggers if trigger_offset is None else trigger_offset,
        retry_count, retry_interval, idle_deadline, idle_wait, priority, max_run_time,
        exit_code, status, flags, *last_run,
    )
    assert len(fixed) == 68
    return (fixed + variable + strings + user + reserved_data + struct.pack("<H", count)
            + b"".join(triggers) + tail)


EVERYTHING_TRIGGERS = [
    # Once, with an end date, repeated every 5 minutes for a day and stopped at its end.
    trigger(ONCE, (2024, 3, 6), (3, 0), end=(2025, 3, 6), duration=1440, interval=5,
            flags=HAS_END_DATE | KILL_AT_DURATION_END),
    trigger(DAILY, (2024, 3, 5), (9, 0), specific=(3, 0, 0)),
    trigger(WEEKLY, (2024, 3, 4), (22, 30), specific=(2, MONDAY | FRIDAY, 0)),
    # Days 1, 15 and 31 (bits 0, 14 and 30) in January and July.
    trigger(MONTHLYDATE, (2024, 1, 1), (0, 0), specific=(0x4001, 0x4000, JANUARY | JULY)),
    trigger(MONTHLYDOW, (2024, 1, 1), (12, 0), specific=(1, TUESDAY, MARCH | SEPTEMBER)),
    trigger(MONTHLYDOW, (2024, 1, 1), (6, 15), specific=(5, SUNDAY | SATURDAY, ALL_MONTHS)),
    trigger(ON_IDLE, (2024, 3, 5), (0, 0)),
    trigger(AT_SYSTEMSTART, (2024, 3, 5), (0, 0)),
    trigger(AT_LOGON, (2024, 3, 5), (0, 0), flags=TRIGGER_DISABLED),
]

EVERYTHING = dict(
    job_uuid="6f1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d",
    retry_count=3, retry_interval=5, idle_deadline=60, idle_wait=10, priority=HIGH,
    max_run_time=259_200_000, exit_code=1, status=READY,
    flags=(INTERACTIVE | DELETE_WHEN_DONE | START_ONLY_IF_IDLE | KILL_ON_IDLE_END
           | DONT_START_IF_ON_BATTERIES | KILL_IF_GOING_ON_BATTERIES | RUN_ONLY_IF_DOCKED
           | HIDDEN | RUN_IF_CONNECTED_TO_INTERNET | RESTART_ON_IDLE_RESUME | SYSTEM_REQUIRED
           | RUN_ONLY_IF_LOGGED_ON | APPLICATION_NAME | 0x00800000),
    # Tuesday 5 March 2024, 09:14:22.123.
    last_run=systemtime(2024, 3, 2, 5, 9, 14, 22, 123),
    app=r"C:\Program Files\Example Tool\tool.exe",
    params=r'--sync "C:\Users\analyst\Documents"',
    workdir=r"C:\ProgramData\Example",
    author=r"HOST01\analyst",
    comment="Every field of the .job format, once \u2013 \u201cquoted\u201d.",
    user_data=b"\x01\x02\x03\x04ABCD",
    # TASKRESERVED1: the start error ERROR_FILE_NOT_FOUND as an HRESULT, and no task flags.
    reserved=struct.pack("<II", 0x80070002, 0),
    triggers=EVERYTHING_TRIGGERS,
    tail=signature(),
)

RUNNING = dict(
    product=WIN7, job_uuid="0a1b2c3d-0000-4000-8000-000000000002", status=RUNNING, instances=1,
    # Monday 2 November 2009, 23:59:58.999.
    last_run=systemtime(2009, 11, 1, 2, 23, 59, 58, 999),
    app=r"C:\WINDOWS\system32\cmd.exe", params=r"/c C:\Temp\backup.bat",
    author=r"HOST01\analyst", reserved=b"",
    triggers=[trigger(DAILY, (2009, 10, 1), (23, 0), specific=(1, 0, 0))],
    tail=signature(),
)

AT1 = dict(
    product=VISTA, job_uuid="0a1b2c3d-0000-4000-8000-000000000003", priority=NORMAL,
    # Friday 7 March 2008, 02:00:00.010.
    last_run=systemtime(2008, 3, 5, 7, 2, 0, 0, 10),
    app=r"C:\Windows\Temp\svc.exe", params="-install", workdir=r"C:\Windows\Temp",
    triggers=[
        trigger(WEEKLY, (2008, 3, 3), (2, 0), specific=(1, MONDAY | WEDNESDAY | FRIDAY, 0)),
        trigger(MONTHLYDATE, (2008, 3, 1), (3, 30), specific=(0x0001, 0x0000, ALL_MONTHS)),
    ],
)


def main():
    everything = job(**EVERYTHING)
    write(TASKS / "Everything.job", everything)
    write(TASKS / "Running.job", job(**RUNNING))
    # A copy of Running.job under another name, for -f.
    write(ROOT / "exports" / "renamed-job.bin", job(**RUNNING))
    write(TASKS / "NeverRan.job", job(
        product=VISTA, job_uuid="0a1b2c3d-0000-4000-8000-000000000004", status=HAS_NOT_RUN,
        flags=APPLICATION_NAME | DELETE_WHEN_DONE, app=r"C:\Users\Public\update.exe",
        author=r"HOST01\analyst", comment="Runs once in 2030.",
        triggers=[trigger(ONCE, (2030, 1, 1), (8, 0))],
    ))
    write(TASKS / "Terminated.job", job(
        product=WIN10, job_uuid="0a1b2c3d-0000-4000-8000-000000000005", status=TERMINATED,
        exit_code=0xC000013A, priority=IDLE,
        # Thursday 29 February 2024, 17:05:00.000.
        last_run=systemtime(2024, 2, 4, 29, 17, 5, 0, 0),
        app="powershell.exe",
        params="-NoProfile -WindowStyle Hidden -EncodedCommand SQBFAFgA",
        workdir=r"C:\Users\analyst\AppData\Local\Temp", author=r"HOST01\analyst",
        triggers=[trigger(DAILY, (2024, 2, 1), (17, 0), duration=60, interval=15,
                          specific=(1, 0, 0))],
    ))
    write(TASKS / "Disabled.job", job(
        product=WIN8, job_uuid="0a1b2c3d-0000-4000-8000-000000000006",
        flags=APPLICATION_NAME | DISABLED, status=DISABLED_STATUS,
        # SCHED_E_ACCOUNT_INFORMATION_NOT_SET as the exit code and
        # SCHED_E_SERVICE_NOT_RUNNING as the start error.
        exit_code=0x8004130F, reserved=struct.pack("<II", 0x80041315, 0),
        # Wednesday 1 May 2013, 08:00:00.250.
        last_run=systemtime(2013, 5, 3, 1, 8, 0, 0, 250),
        app=r"C:\Tools\sync.exe", author=r"HOST01\analyst", priority=REALTIME,
        triggers=[trigger(AT_LOGON, (2013, 4, 1), (0, 0))],
    ))
    write(TASKS / "At1.job", job(**AT1))
    # The same task in both stores: Windows Vista and later register a task created through the
    # Task Scheduler 1.0 API in System32\Tasks too, and keep its .job file.
    write(TASKS / "At2.job", job(
        product=WIN81, job_uuid="0a1b2c3d-0000-4000-8000-000000000007",
        last_run=systemtime(2015, 6, 1, 1, 4, 30, 0, 0),
        app=r"C:\Windows\Temp\collect.cmd", author=r"HOST01\analyst",
        triggers=[trigger(DAILY, (2015, 6, 1), (4, 30), specific=(1, 0, 0))],
    ))
    write(SYSTEM32_TASKS / "At2", utf16(AT2_XML))

    # Unknown versions, status and trigger type, a trigger of another size with reserved
    # fields set, a weekday that is not the date's and a priority that is no class.
    write(TASKS / "Unknown.job", job(
        product=0x0B00, file_version=2, job_uuid="0a1b2c3d-0000-4000-8000-000000000008",
        status=0x00041399, priority=0,
        # 5 March 2024 was a Tuesday (2), not a Friday (5).
        last_run=systemtime(2024, 3, 5, 5, 10, 0, 0, 0),
        app=r"C:\Tools\next.exe",
        triggers=[
            trigger(9, (2024, 3, 5), (10, 0), specific=(7, 8, 9), size=0x20, reserved1=1,
                    padding=2, reserved2=3, reserved3=4),
            trigger(MONTHLYDOW, (2024, 3, 5), (10, 0), specific=(6, MONDAY, MARCH)),
        ],
    ))
    # The application name offset points into the fixed-length section and the trigger offset
    # past the end of the file: the strings and triggers are read where they follow.
    write(TASKS / "BadOffsets.job", job(
        job_uuid="0a1b2c3d-0000-4000-8000-000000000009", app=r"C:\Tools\offsets.exe",
        params="-a", app_offset=0x10, trigger_offset=0x7FFF,
        triggers=[trigger(DAILY, (2024, 3, 5), (8, 0), specific=(1, 0, 0))],
    ))
    # Four bytes between the running instance count and the strings, which the application
    # name offset skips.
    write(TASKS / "Shifted.job", job(
        job_uuid="0a1b2c3d-0000-4000-8000-00000000000a", app=r"C:\Tools\shifted.exe",
        gap=b"\xEE\xEE\xEE\xEE",
        triggers=[trigger(DAILY, (2024, 3, 5), (8, 0), specific=(1, 0, 0))],
    ))
    # A comment whose length runs far past the end of the file: its readable part is kept and
    # the triggers are found by the trigger offset.
    long_strings = (ustr(r"C:\Tools\long.exe") + ustr(None) + ustr(None)
                    + ustr(r"HOST01\analyst") + struct.pack("<H", 0x7FFF)
                    + "Cut here".encode("utf-16-le") + b"\0\0")
    long_job = job(
        job_uuid="0a1b2c3d-0000-4000-8000-00000000000b", app=None, raw_strings=long_strings,
        triggers=[trigger(WEEKLY, (2024, 3, 5), (8, 0), specific=(1, MONDAY, 0))],
    )
    write(TASKS / "LongString.job", long_job)
    # A trigger count of 500 with two triggers.
    write(TASKS / "TriggerCount.job", job(
        job_uuid="0a1b2c3d-0000-4000-8000-00000000000c", app=r"C:\Tools\count.exe",
        trigger_count=500,
        triggers=[trigger(DAILY, (2024, 3, 5), (8, 0), specific=(1, 0, 0)),
                  trigger(ON_IDLE, (2024, 3, 5), (0, 0))],
    ))
    # 300 triggers: the first 256 are decoded.
    write(TASKS / "ManyTriggers.job", job(
        job_uuid="0a1b2c3d-0000-4000-8000-00000000000d", app=r"C:\Tools\many.exe",
        triggers=[trigger(ONCE, (2024, 1 + i // 28 % 12, 1 + i % 28), (i % 24, 0))
                  for i in range(300)],
    ))
    # Cut inside the fixed-length section, and inside the third trigger.
    write(TASKS / "TruncatedHeader.job", everything[:40])
    third = everything.index(EVERYTHING_TRIGGERS[2])
    write(TASKS / "TruncatedTrigger.job", everything[:third + 20])
    # Values out of range: a last run in month 13, a begin date that does not exist, a start
    # time of 25:61, an end date flag with no end date, a priority with two classes, reserved
    # data of 4 bytes, an author without its NUL, a comment with a lone surrogate and bytes
    # after the triggers that are not a signature.
    bad_strings = (ustr(r"C:\Tools\bad.exe") + ustr(None) + ustr(None)
                   + struct.pack("<H", 6) + "HOST01".encode("utf-16-le")
                   + struct.pack("<H", 4) + b"A\0\x00\xD8B\0\0\0")
    write(TASKS / "BadValues.job", job(
        job_uuid="0a1b2c3d-0000-4000-8000-00000000000e", priority=NORMAL | IDLE,
        last_run=systemtime(2024, 13, 0, 1, 0, 0, 0, 0), app=None, raw_strings=bad_strings,
        reserved=struct.pack("<I", 0x80070005),
        triggers=[trigger(DAILY, (2023, 2, 29), (25, 61), flags=HAS_END_DATE,
                          specific=(1, 0, 0))],
        tail=b"\x02\x00\x01\x00" + b"\xAB" * 6,
    ))
    # Task XML saved under a .job name: read as XML.
    write(TASKS / "Exported.job", utf16(EXPORTED_XML))
    write(TASKS / "Empty.job", b"")
    write(TASKS / "Zeros.job", bytes(256))
    # The Task Scheduler's state file and the folder's shell settings, which are not tasks.
    write(TASKS / "SA.DAT", bytes.fromhex("0a000000") + bytes(range(16)))
    write(TASKS / "desktop.ini",
          utf16("[.ShellClassInfo]\nCLSID={d6277990-4c6a-11cf-8d87-00aa0060f5bf}\n"))


AT2_XML = """<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.1" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>HOST01\\analyst</Author>
    <URI>\\At2</URI>
  </RegistrationInfo>
  <Triggers>
    <CalendarTrigger>
      <StartBoundary>2015-06-01T04:30:00</StartBoundary>
      <ScheduleByDay>
        <DaysInterval>1</DaysInterval>
      </ScheduleByDay>
    </CalendarTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>S-1-5-18</UserId>
    </Principal>
  </Principals>
  <Actions Context="Author">
    <Exec>
      <Command>C:\\Windows\\Temp\\collect.cmd</Command>
    </Exec>
  </Actions>
</Task>
"""

EXPORTED_XML = """<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <URI>\\Exported</URI>
  </RegistrationInfo>
  <Actions>
    <Exec>
      <Command>C:\\Tools\\exported.exe</Command>
    </Exec>
  </Actions>
</Task>
"""

if __name__ == "__main__":
    main()
