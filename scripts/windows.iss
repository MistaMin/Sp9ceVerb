; Windows installer (unsigned). Built by .github/workflows/native-builds.yml:
;   ISCC -DVersion=1.1.1-Beta -DArt=<folder holding Sp9ceVerb.{vst3,clap,lv2}> scripts\windows.iss
[Setup]
AppId=com.opengrid.sp9ceverb
AppName=Sp9ceVerb
AppVersion={#Version}
AppPublisher=OpenGrid
AppPublisherURL=https://opengrid.studio
AppCopyright=Copyright (c) 2026 Marcos Quirino Deida
DefaultDirName={commonpf}\OpenGrid\Sp9ceVerb
DisableDirPage=yes
DisableProgramGroupPage=yes
LicenseFile=..\BINARY_LICENSE.txt
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
OutputDir=..\dist\release
OutputBaseFilename=Sp9ceVerb-{#Version}-windows-x64-setup

[Types]
Name: "full"; Description: "All formats"
Name: "custom"; Description: "Choose formats"; Flags: iscustom

[Components]
Name: "vst3"; Description: "VST3"; Types: full custom
Name: "clap"; Description: "CLAP"; Types: full custom
Name: "lv2"; Description: "LV2"; Types: full custom

[Files]
Source: "{#Art}\Sp9ceVerb.vst3\*"; DestDir: "{commoncf}\VST3\Sp9ceVerb.vst3"; Flags: recursesubdirs ignoreversion; Components: vst3; Excludes: "Thumbs.db,.DS_Store,._*"
Source: "{#Art}\Sp9ceVerb.clap"; DestDir: "{commoncf}\CLAP"; Flags: ignoreversion; Components: clap
Source: "{#Art}\Sp9ceVerb.lv2\*"; DestDir: "{commoncf}\LV2\Sp9ceVerb.lv2"; Flags: recursesubdirs ignoreversion; Components: lv2; Excludes: "Thumbs.db,.DS_Store,._*"
Source: "..\LICENSE"; DestDir: "{app}"
Source: "..\BINARY_LICENSE.txt"; DestDir: "{app}"
Source: "..\THIRD_PARTY_LICENSES.md"; DestDir: "{app}"
Source: "..\README.md"; DestDir: "{app}"
Source: "..\CHANGELOG.md"; DestDir: "{app}"
Source: "..\Licenses\*"; DestDir: "{app}\Licenses"; Excludes: "Thumbs.db,.DS_Store,._*"
Source: "{#Art}\Sp9ceVerb.vst3\Contents\Resources\VST3-SDK-LICENSE.txt"; DestDir: "{app}\Licenses"
