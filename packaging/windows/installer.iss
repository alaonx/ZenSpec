#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppName=ZenSpec
AppVersion={#AppVersion}
AppPublisher=ZenSpec Open Source
AppPublisherURL=https://github.com/alaonx/ZenSpec
AppSupportURL=https://github.com/alaonx/ZenSpec/issues
AppUpdatesURL=https://github.com/alaonx/ZenSpec/releases
DefaultDirName={autopf}\ZenSpec
DefaultGroupName=ZenSpec
OutputDir=..\..\dist
OutputBaseFilename=zenspec-{#AppVersion}-windows-x64-setup
SetupIconFile=..\..\assets\app_icon.ico
UninstallDisplayIcon={app}\zenspec.exe
Compression=lzma2/max
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
LicenseFile=..\..\LICENSE

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"
Name: "autostart"; Description: "Start ZenSpec automatically at login (background Alt+Space launcher)"; GroupDescription: "System integration:"; Flags: unchecked

[Files]
Source: "..\..\target\x86_64-pc-windows-msvc\release\zenspec.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\ZenSpec"; Filename: "{app}\zenspec.exe"
Name: "{autodesktop}\ZenSpec"; Filename: "{app}\zenspec.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "ZenSpec"; ValueData: """{app}\zenspec.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\zenspec.exe"; Description: "Launch ZenSpec"; Flags: nowait postinstall skipifsilent
