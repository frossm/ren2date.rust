# Ren2Date
Ren2Date will rename a file in various ways, using the current date & time.  Useful for log files, bank statements, and other time based data.

### High Level Usage
There are two ways to choose the name of the renamed file. The first is to simply choose one of the pre-defined patterns using the `-p NUM` switch.  I'm happy to add other pre-defined style if you like, just create an issue in [GitHub](https://github.com/frossm/ren2date.rust/issues).  

The second, and more flexible way, it so create a custom template.  Ren2Date will replace the placeholders with the current year, month, day, hour, min, or seconds.  This is defined with the `-c PLACEHOLDER` format.  Below is the usage information for Ren2Date.

###  Default
The predefined style 0 `YYYY-MM-DD_filename.ext` is the default if no preset `-p` or custom `-c` switches are provided. 

### Installation
The binaries are generated for Windows, Linux, and MacOS.  I only have the ability to test Windows and Linux. For normal usage, there is no installation needed.  You simply extract the executable file from GitHub and run it per the usage below.  To remove it just delete the file.

### Usage Examples
- `ren2date BankStatement.pdf`
- -> 2026-12-03_BankStatement.pdf
---
- `ren2date -p 11 Electric_Bill.csv`
- -> Electric_Bill20261203.csv
---
- `ren2date -c month-MM-hour-HH This-is-a-long-filename`
- -> month-12-hour-13
---
- `ren2date -c FILENAME_HH-NN-SS.EXT abby.normal`
- -> abby_13-32-45.normal

### Getting Help
HomePage:  https://github.com/frossm/ren2date.rust

If there are suggestions or bugs, please raise an issue in [GitHub](https://github.com/frossm/ren2date.rust/issues) and I'll be notified.

The program's help is below access display with the `-h` command line switch.
```
Ren2Date will rename one or more files to a timestap based name

Usage: ren2date.exe [OPTIONS] [FILENAME]...

Arguments:
  [FILENAME]...
          Files to rename with the timestamp

Options:
  -p, --preset <PRESET>
          Select the style from predefined templates (00-17)

          Predefined Styles:
            00 - YYYY-MM-DD_filename.ext     01 - YYYY-MM-DD-filename.ext
            02 - YYYY_MM_DD_filename.ext     03 - YYYYMMDD-filename.ext
            04 - YYYYMMDD_filename.ext       05 - MM-DD-YYYY-filename.ext
            06 - MM_DD_YYYY_filename.ext     07 - MMDDYYYY-filename.ext
            08 - MMDDYYYY-filename.ext       09 - filename-YYYY-MM-DD.ext
            10 - filename_YYYY_MM_DD.ext     11 - filenameYYYYMMDD.ext
            12 - filenameYYYYMMDD.ext        13 - filename-MM-DD-YYYY.ext
            14 - filename_MM_DD_YYYY.ext     15 - filename-MMDDYYYY.ext
            16 - filename_MMDDYYYY.ext       17 - YYYY-MM-DD_HH-MM-SS_filename.ext


  -c, --custom <CUSTOM_STYLE>
          You may include a string with placeholders.  These will be replaced when renaming
          Please note that the placeholders are case sensitive

            YYYY - Current Year            MM - Current Month Number
            DD   - Current Day Number      HH - Current Hour
            NN   - Current Minute          SS - Current Seconds

          Example:  ren2date -c FirewallLog3312_YYYY-MM-DD_HH:NN:SS

  -D, --debug
          Start in debug mode

  -v, --version-info
          Display the program version and latest GitHub release

  -q, --quiet
          Quiet mode: Only errors / failures will be displayed

  -h, --help
          Print full help information

  -V, --version
          Print version
```
