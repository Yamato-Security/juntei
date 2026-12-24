#!/usr/bin/env python3
"""Write the synthetic scheduled task files in test_files/scheduled_tasks/synthetic/.

Run from any directory: python3 make_synthetic.py. The same bytes are written on every run.
Every name, path, account and address is invented (host01, analyst, example.com and
documentation addresses).
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parent / "synthetic"
TASKS = ROOT / "C" / "Windows" / "System32" / "Tasks"
NS = "http://schemas.microsoft.com/windows/2004/02/mit/task"


def utf16le(text):
    """UTF-16LE with a byte order mark and CRLF line ends, as the Task Scheduler writes."""
    return b"\xff\xfe" + text.replace("\n", "\r\n").encode("utf-16-le")


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


EVERYTHING = f"""<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.6" xmlns="{NS}">
  <RegistrationInfo>
    <Date>2024-03-05T09:14:22.1234567</Date>
    <Author>HOST01\\analyst</Author>
    <Version>2.1</Version>
    <Description>Every element of the schema, once.</Description>
    <URI>\\Everything</URI>
    <Source>Synthetic test</Source>
    <Documentation>https://example.com/docs/everything</Documentation>
    <SecurityDescriptor>D:(A;;FA;;;BA)(A;;FA;;;SY)(A;;FR;;;AU)</SecurityDescriptor>
  </RegistrationInfo>
  <Triggers>
    <BootTrigger id="boot">
      <Delay>PT2M</Delay>
      <ExecutionTimeLimit>PT1H</ExecutionTimeLimit>
    </BootTrigger>
    <LogonTrigger>
      <Enabled>false</Enabled>
      <UserId>HOST01\\analyst</UserId>
      <Delay>PT30S</Delay>
    </LogonTrigger>
    <IdleTrigger />
    <TimeTrigger>
      <StartBoundary>2024-03-06T03:00:00</StartBoundary>
      <EndBoundary>2025-03-06T03:00:00Z</EndBoundary>
      <RandomDelay>PT10M</RandomDelay>
      <Repetition>
        <Interval>PT5M</Interval>
        <Duration>P1D</Duration>
        <StopAtDurationEnd>true</StopAtDurationEnd>
      </Repetition>
    </TimeTrigger>
    <CalendarTrigger>
      <StartBoundary>2024-03-05T09:00:00+09:00</StartBoundary>
      <ScheduleByDay>
        <DaysInterval>3</DaysInterval>
      </ScheduleByDay>
    </CalendarTrigger>
    <CalendarTrigger>
      <StartBoundary>2024-03-04T22:30:00-05:00</StartBoundary>
      <ScheduleByWeek>
        <WeeksInterval>2</WeeksInterval>
        <DaysOfWeek>
          <Monday />
          <Friday />
        </DaysOfWeek>
      </ScheduleByWeek>
    </CalendarTrigger>
    <CalendarTrigger>
      <StartBoundary>2024-01-01T00:00:00</StartBoundary>
      <ScheduleByMonth>
        <DaysOfMonth>
          <Day>1</Day>
          <Day>15</Day>
          <Day>Last</Day>
        </DaysOfMonth>
        <Months>
          <January />
          <July />
        </Months>
      </ScheduleByMonth>
    </CalendarTrigger>
    <CalendarTrigger>
      <StartBoundary>2024-01-01T12:00:00Z</StartBoundary>
      <ScheduleByMonthDayOfWeek>
        <Weeks>
          <Week>1</Week>
          <Week>Last</Week>
        </Weeks>
        <DaysOfWeek>
          <Tuesday />
        </DaysOfWeek>
        <Months>
          <March />
          <September />
        </Months>
      </ScheduleByMonthDayOfWeek>
    </CalendarTrigger>
    <EventTrigger>
      <Subscription>&lt;QueryList&gt;&lt;Query Id="0" Path="Security"&gt;&lt;Select Path="Security"&gt;*[System[(EventID=4625)]]&lt;/Select&gt;&lt;Suppress Path="Security"&gt;*[EventData[Data[@Name='TargetUserName']='guest']]&lt;/Suppress&gt;&lt;/Query&gt;&lt;/QueryList&gt;</Subscription>
      <Delay>PT1M</Delay>
      <PeriodOfOccurrence>PT10M</PeriodOfOccurrence>
      <NumberOfOccurrences>5</NumberOfOccurrences>
      <MatchingElement>Event/System/Computer</MatchingElement>
      <ValueQueries>
        <Value name="TargetUser">Event/EventData/Data[@Name='TargetUserName']</Value>
        <Value name="Source">Event/EventData/Data[@Name='IpAddress']</Value>
      </ValueQueries>
    </EventTrigger>
    <RegistrationTrigger>
      <Delay>PT15S</Delay>
    </RegistrationTrigger>
    <SessionStateChangeTrigger>
      <StateChange>RemoteConnect</StateChange>
    </SessionStateChangeTrigger>
    <SessionStateChangeTrigger>
      <UserId>S-1-5-18</UserId>
      <StateChange>SessionLock</StateChange>
    </SessionStateChangeTrigger>
    <WnfStateChangeTrigger>
      <StateName>7508BCA3380C960C</StateName>
      <Data>01</Data>
      <DataOffset>0</DataOffset>
    </WnfStateChangeTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>HOST01\\analyst</UserId>
      <LogonType>Password</LogonType>
      <DisplayName>Analyst</DisplayName>
      <RunLevel>HighestAvailable</RunLevel>
      <ProcessTokenSidType>Unrestricted</ProcessTokenSidType>
      <RequiredPrivileges>
        <Privilege>SeBackupPrivilege</Privilege>
        <Privilege>SeDebugPrivilege</Privilege>
      </RequiredPrivileges>
    </Principal>
  </Principals>
  <Settings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <RestartOnFailure>
      <Interval>PT5M</Interval>
      <Count>3</Count>
    </RestartOnFailure>
    <MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>false</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <NetworkProfileName>Office</NetworkProfileName>
    <RunOnlyIfNetworkAvailable>true</RunOnlyIfNetworkAvailable>
    <WakeToRun>true</WakeToRun>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
    <DeleteExpiredTaskAfter>P30D</DeleteExpiredTaskAfter>
    <IdleSettings>
      <Duration>PT10M</Duration>
      <WaitTimeout>PT1H</WaitTimeout>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>true</RestartOnIdle>
    </IdleSettings>
    <NetworkSettings>
      <Name>Office</Name>
      <Id>{{6F5C6A2E-0000-4000-8000-000000000001}}</Id>
    </NetworkSettings>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <UseUnifiedSchedulingEngine>true</UseUnifiedSchedulingEngine>
    <DisallowStartOnRemoteAppSession>true</DisallowStartOnRemoteAppSession>
    <MaintenanceSettings>
      <Period>P1D</Period>
      <Deadline>P7D</Deadline>
      <Exclusive>true</Exclusive>
    </MaintenanceSettings>
    <Volatile>false</Volatile>
  </Settings>
  <Data>task data &amp; more</Data>
  <Actions Context="Author">
    <Exec id="RunTool">
      <Command>"C:\\Program Files\\Example Tool\\tool.exe"</Command>
      <Arguments>--sync "C:\\Users\\analyst\\Documents" &gt; C:\\ProgramData\\Example\\log.txt</Arguments>
      <WorkingDirectory>C:\\ProgramData\\Example</WorkingDirectory>
    </Exec>
    <ComHandler>
      <ClassId>{{0F87369F-A4E5-4CFC-BD3E-73E6154572DD}}</ClassId>
      <Data><Settings mode="full"><Interval>5</Interval></Settings></Data>
    </ComHandler>
    <SendEmail>
      <Server>smtp.example.com</Server>
      <Subject>Task finished</Subject>
      <To>soc@example.com</To>
      <Cc>it@example.com</Cc>
      <Bcc>audit@example.com</Bcc>
      <ReplyTo>noreply@example.com</ReplyTo>
      <From>host01@example.com</From>
      <HeaderFields>
        <HeaderField>
          <Name>X-Priority</Name>
          <Value>1</Value>
        </HeaderField>
      </HeaderFields>
      <Body>First line
second line</Body>
      <Attachments>
        <File>C:\\ProgramData\\Example\\log.txt</File>
      </Attachments>
    </SendEmail>
    <ShowMessage>
      <Title>Notice</Title>
      <Body>The sync is done.</Body>
    </ShowMessage>
  </Actions>
</Task>
"""

# A task registered with a password that runs an encoded PowerShell command every five
# minutes, hidden: the kind of task an intruder leaves.
UPDATER = f"""<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="{NS}">
  <RegistrationInfo>
    <Date>2024-03-05T10:02:11+09:00</Date>
    <Author>HOST01\\analyst</Author>
    <URI>\\Updater</URI>
  </RegistrationInfo>
  <Triggers>
    <TimeTrigger>
      <Repetition>
        <Interval>PT5M</Interval>
        <StopAtDurationEnd>false</StopAtDurationEnd>
      </Repetition>
      <StartBoundary>2024-03-05T10:05:00</StartBoundary>
      <Enabled>true</Enabled>
    </TimeTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>HOST01\\analyst</UserId>
      <LogonType>Password</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <Hidden>true</Hidden>
    <ExecutionTimeLimit>PT72H</ExecutionTimeLimit>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>powershell.exe</Command>
      <Arguments>-NoProfile -WindowStyle Hidden -EncodedCommand SQBFAFgAIAAoAE4AZQB3AC0ATwBiAGoAZQBjAHQAIABOAGUAdAAuAFcAZQBiAEMAbABpAGUAbgB0ACkA</Arguments>
    </Exec>
  </Actions>
</Task>
"""

# Two principals: the actions' Context chooses the second.
CONTEXTS = f"""<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.3" xmlns="{NS}">
  <RegistrationInfo>
    <Date>2024-03-07T08:00:00Z</Date>
    <URI>\\Folder\\Contexts</URI>
  </RegistrationInfo>
  <Principals>
    <Principal id="Users">
      <GroupId>S-1-5-32-545</GroupId>
    </Principal>
    <Principal id="LocalSystem">
      <UserId>S-1-5-18</UserId>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Actions Context="LocalSystem">
    <Exec>
      <Command>%windir%\\system32\\cleanmgr.exe</Command>
      <Arguments>/autoclean</Arguments>
    </Exec>
    <Exec>
      <Command>%windir%\\system32\\defrag.exe</Command>
      <Arguments>-c -h</Arguments>
    </Exec>
  </Actions>
</Task>
"""

# A schtasks /query /xml export in UTF-8, copied into the Tasks folder under another name: its
# URI is not its path.
EXPORT_UTF8 = f"""<?xml version="1.0" encoding="UTF-8"?>
<Task version="1.2" xmlns="{NS}">
  <RegistrationInfo>
    <URI>\\Original Name</URI>
    <Description>Exported with schtasks /query /xml and saved as UTF-8 – “quoted”.</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <GroupId>S-1-5-4</GroupId>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <Enabled>false</Enabled>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>C:\\Users\\Public\\run.bat</Command>
    </Exec>
  </Actions>
</Task>
"""

# Elements, attributes and namespaces the schema does not have, a repeated element, a Context that
# names no principal and values that are not what the schema allows.
UNKNOWN = f"""<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="{NS}" xmlns:x="urn:example:extra" x:origin="tool">
  <RegistrationInfo>
    <Date>last tuesday</Date>
    <Author>First author</Author>
    <Author>Second author</Author>
    <x:Ticket>INC-1001</x:Ticket>
  </RegistrationInfo>
  <Triggers>
    <TimeTrigger flavor="extra">
      <StartBoundary>2024-13-40T25:00:00</StartBoundary>
      <Colour>blue</Colour>
    </TimeTrigger>
    <CalendarTrigger>
      <StartBoundary>2024-03-01T00:00:00</StartBoundary>
    </CalendarTrigger>
    <FutureTrigger>
      <Something>1</Something>
    </FutureTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>HOST01\\analyst</UserId>
    </Principal>
  </Principals>
  <Settings>
    <Enabled>maybe</Enabled>
    <Shiny>true</Shiny>
  </Settings>
  <Extension>kept as written</Extension>
  <Actions Context="Nobody">
    <Exec>
      <Command>cmd.exe</Command>
      <Arguments>/c echo &#x41;&#66;</Arguments>
      <x:Note>extra</x:Note>
    </Exec>
    <Exec>
      <Arguments>no command</Arguments>
    </Exec>
    <ComHandler />
    <RunScript>
      <Path>C:\\script.vbs</Path>
    </RunScript>
  </Actions>
</Task>
"""

NO_ACTIONS = f"""<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="{NS}">
  <RegistrationInfo>
    <Date>2024-03-08T12:00:00.5Z</Date>
    <URI>\\NoActions</URI>
  </RegistrationInfo>
  <Triggers>
    <BootTrigger />
  </Triggers>
  <Actions Context="Author" />
</Task>
"""

# A document type declaration with an external entity, and an entity no declaration defines:
# neither is expanded.
ENTITIES = f"""<?xml version="1.0" encoding="UTF-16"?>
<!DOCTYPE Task [<!ENTITY secret SYSTEM "file:///C:/Windows/win.ini">]>
<Task version="1.2" xmlns="{NS}">
  <RegistrationInfo>
    <Date>2024-03-09T00:00:00</Date>
    <Description>&secret;</Description>
  </RegistrationInfo>
  <Actions>
    <Exec>
      <Command>notepad.exe</Command>
      <Arguments>&undefined;</Arguments>
    </Exec>
  </Actions>
</Task>
"""

NOT_A_TASK = """<?xml version="1.0" encoding="UTF-16"?>
<QueryList>
  <Query Id="0" Path="System">
    <Select Path="System">*</Select>
  </Query>
</QueryList>
"""


def main():
    write(TASKS / "Everything", utf16le(EVERYTHING))
    write(TASKS / "Updater", utf16le(UPDATER))
    write(TASKS / "Folder" / "Contexts", utf16le(CONTEXTS))
    write(TASKS / "Folder" / "Renamed Export", EXPORT_UTF8.encode("utf-8"))
    write(TASKS / "Unknown", utf16le(UNKNOWN))
    write(TASKS / "NoActions", utf16le(NO_ACTIONS))
    # UTF-16 big endian with a byte order mark.
    write(
        TASKS / "BigEndian",
        b"\xfe\xff" + UPDATER.replace("\\Updater", "\\BigEndian").encode("utf-16-be"),
    )
    # UTF-16LE without a byte order mark, followed by NUL padding (as in a carved copy).
    write(
        TASKS / "Padded",
        CONTEXTS.replace("\\Folder\\Contexts", "\\Padded").encode("utf-16-le") + b"\0" * 64,
    )
    # Cut short inside the first action's arguments.
    whole = utf16le(UPDATER.replace("\\Updater", "\\Truncated"))
    cut = whole.index("-WindowStyle".encode("utf-16-le"))
    write(TASKS / "Truncated", whole[:cut])
    # A mismatched end tag in the triggers: what was read before it is kept.
    write(
        TASKS / "Malformed",
        utf16le(
            UPDATER.replace("\\Updater", "\\Malformed").replace(
                "</StartBoundary>", "</StartTime>"
            )
        ),
    )
    write(TASKS / "Entities", utf16le(ENTITIES))
    write(TASKS / "NotATask", utf16le(NOT_A_TASK))
    write(TASKS / "Empty", b"")
    # An export outside the Tasks folder, for -f.
    write(ROOT / "exports" / "Updater.xml", utf16le(UPDATER))


if __name__ == "__main__":
    main()
