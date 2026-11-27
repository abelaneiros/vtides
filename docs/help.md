# vtides help

This help text is converted from the original WXTide32 4.7 help file (WXTide32.rtf) by Michael Hopper.
vtides 1.0.0 is a command line program: everything about windows, menus, dialogs, the locator map,
graphs, clocks, the tooltray icon, printing and bitmaps applies only to the original WXTide32 graphical
program and is kept here for reference. The command line switches are listed in the "Command Line Switches" section
and by `vtides -help`.

## Overview

WXTide32 by Mike Hopper provides tide and current predictions for more than 9,500 stations around the world.  Data can be displayed in a variety of graphical formats and also in a textual form listing daily tides, incremental levels or a full month calendar.  Predictions can be performed on any date between 1970 and 2038.

This program and the output it produces has NOT been verified by any official authorizing agency so the determination of suitability as to purpose or use is left to the user.  This means that you should not rely solely on the tide predictions from this program but should use any and all available sources before making any decisions.

Features
Predicts tides from 1970 through 2037.
More than 9,500 tide stations worldwide with 160 in England, Ireland and Scotland.
More than 300 tidal current stations, all in North America.
User station manager to easily add custom tide and current subordinate stations.
Text outputs: daily tide list, monthly calendar, incremental tide.
Graphic modes: tide clock, realtime graph, scrolling graph, overview.
Each graphic mode has separate display options and window settings.
Supports legacy ASCII text and new binary TCD harmonic constituent files.
Supports user-installed World Vector Shoreline (WVS) map files.
Can play user-installed ship's bells sounds on the 1/2 hour.
Designed for interactive use but can also be used from other programs.
Generates BMP graphics and text tide CSV spreadsheet files.
Worldwide timezones, solar/lunar events, recent stations, real-time tide state icon.
Low resource usage typically 4 MB disk, 5 MB RAM active, 1 MB as icon.
Tested on Windows 9x, NT4, 2000, ME, XP.
Self-contained, nothing else needed.
Context sensitive help and all "C" source code included.

All source code for the program and support utilities is included in the distribution and released under GNU General Public License (enclosed).  You are allowed to change the code and program any way you like so long as it is for non-commercial purposes and you leave appropriate credit for the original authors.  This software is copyrighted and you are not allowed to use the program, or any part of it, in a commercial product.  A commercial product is any use for which compensation is received.  You are only allowed to charge nominal distribution fees such as a charge for generating a CDROM.

Important note:  Data for some stations in England, Scotland and Ireland are once again part of the database. Following is the qualifier for use of that data from the Xtide site:

The harmonic constants used to perform tide predictions for locations in the U.K. are derived from sea level data obtained from the British Oceanographic Data Centre (BODC) based at the Proudman Oceanographic Laboratory, Liverpool.  The predictions are not the same as those computed by the Proudman Oceanographic Laboratory, which uses its own sets of harmonic constants.

The data were supplied by the British Oceanographic Data Centre as part of the function of the National Tidal & Sea Level Facility, hosted by the Proudman Oceanographic Laboratory and funded by the Department for Environment, Food and Rural Affairs and the Natural Environment Research Council.

The text of the letter from Proudman Oceanographic Laboratory granting permission and stating conditions for using the BODC data to derive harmonic constants is available at http://www.flaterco.com/xtide/proudman_2003-11.txt.  A scan of the letter is available at http://www.flaterco.com/xtide/proudman_2003-11.pdf.

The license agreement for the BODC data itself is available at http://www.flaterco.com/xtide/ntslf_licence_agreement.pdf.  Please note that none of the BODC data has been redistributed.  Only harmonic constants derived from that data have been made available.

Quick Links
To see What's New in this version, look in the Revision History section.
Having trouble? Try the FAQ section first.
To remove the program, please read the uninstall section.
Program support can be found at http://WXTide32.com

Much of this help file has been shamelessly lifted from the WinTide program by Paul Roberts.  While every attempt has been made to update the contents for WXTide32, I may have missed something.  Please bear with me when you find mistakes.

## Main graphics screen

The main screen shows predicted tides or currents presented in a variety of formats also called modes.  The different display modes can be selected from the main menu or as single key presses.  The different modes are:
Clock     - a realtime snapshot of the current tide situation,
Realtime     - a realtime graph centered on the current time,
Graph     - a static scrollable graphic view,
Overview     - a static scrollable quick view graph of several days of tides,
Text.    - presentations of daily tides, monthly tide calendar, or incremental tides in text form.

All graphics modes show the water level, whether the water is rising or falling, and additional information such as the present and predicted tide levels (or speeds) and time for high and low tides, sunrise and sunset times, and moon phase changes.  The color of the water gives a visual indication of the direction of tide. The water is blue if it is flooding, green if it is ebbing.  The sunrise and sunset times are shown by changes in the background colors; generally, daylight hours are a light yellow and nighttime hours are gray.  Window placement and size are individually maintained for each mode.

Several tools and controls are common to most, if not all display modes and are described in this section.  These include the Astronomical Information Box, Scroll Bar, Crosshair, Date Picker, and Tooltray icon.

The colors of the various elements of the screen and the text fonts can be changed from the colors menu.  All the other display options can be changed from the preferences menu.  The station for which tide predictions are generated can be changed from the station locator menu.

  Clock Mode
Selected by pressing "K", the tide clock shows the current water level and the predicted times of the next high and low tides and optionally, the current time. This is a realtime mode so the display updates once per minute.

  Realtime Mode
Selected by pressing "R", the Realtime mode presents a graph showing the state of the tide centered about the current time.  The point in the center, marked by a '+' sign, shows the tide level and trend and will, at a glance, show whether the tide is rising or falling and when the next low and high tide will be.  Like the Clock mode, this is a realtime mode and the display updates once per minute.

  Graph Mode
The Graph mode (the "G" key) presents a display similar to the Realtime mode with several important differences.  The tide graph can be started at any time in the prediction year range instead of always being centered on the current time. Also, all tide events and mark level crossings are annotated, not just the next high and low tide, and depth lines are drawn across the screen.  The final difference is that the graph does not update every minute.  Once the display is drawn, it will not change. The start date for the Graph and Overview modes can be changed by the scroll bar, or set to specific dates by the Date Picker control or by the -gstart command line switch.

  Overview Mode
The Overview mode (the "O" key) is a variation of the Graph mode with options set to display a squeezed and decluttered tide display.  The default horizontal aspect for overview mode is 0.15 which can easily show 14 days of tides in a 1000 pixel wide window.  Like the Graph mode, the display is static and does not update.

If the crosshair is being used in the overview mode and then the program switched to graph mode, the overview crosshair time will be centered on the new graph.  This lets an area of interest be located in overview mode then looked at in detail in graph mode.

  Astronomical Information Box
Clicking with the left mouse button anywhere inside the main graph window brings up an information box showing the time, date, and tide level under the mouse pointer and astronomical data such as sunrise, sunset, moonrise and moonset times, the current phase of the moon and when the next moon phase will occur.  The astronomical data is based on the Latitude and Longitude of the station currently in use.

  Scroll Bar in Graph and Overview modes
If enabled from the preferences menu, a time Scroll bar will appear on the bottom edge of the graphics screen with a small button on the left.  This scroll bar can be used in three ways, click on a left or right arrow button to move 1 hour, click in the scroll area to move 1 screen width in time, or click and drag the scroll thumb.  If you drag the thumb, a small pop-up window will appear that will show the date that will be displayed when you release the thumb.  The thumb has varying degrees of sensitivity.  You can move ±30 days followed by ±12 months and finally by years.  The varying sensitivity means that near the edges of the data set (1970 and 2037) the thumb will not appear in exactly the relative linear position you might expect.

The small button on the left is labeled either Now or Goto which allows the display time to be set or reverted to the present time.  This button can be accessed from the keyboard by Alt-N or Alt-G.  If the display has been changed from current time, the button will be labeled Now and pressing it, or the Home key, will restore the graph to the current time.  If the present time is current, and the button is labeled Goto, pressing it will bring up a Date Picker control.

  Crosshair
In the Graph, Overview and Realtime modes, a crosshair can be displayed.  The Crosshair is initially turned off and when either the Left or Right Arrow key is pressed, the crosshair appears along with a small box at the top of the window showing the time and tide height.  The Left Arrow and Right Arrow keys move the crosshair to the previous or next -incremental interval (default one hour).  Using Ctl-Left and Ctl-Right keys move the crosshair to the previous or next tide event.  The Escape key will hide the crosshair.  In the Graph mode, moving the Crosshair beyond the window will scroll the display to keep the crosshair in view.

The Home key will center a slewed Graph mode display and Crosshair on the current time.

  Date Picker Control
The date picker control is selected from graph or text modes and is used to select the starting date.  The control consists of a calendar display with controls for setting a month, day and year, and a today control which will revert the date to the current date.  The arrow, home/end and page keys do pretty much what you would expect or you can use the mouse to scroll and pick dates.

  Tooltray Icon
A real-time tide state icon can be displayed in the tooltray.  Updated once a minute, it shows the present tidal state of the active station.  The icon is filled with the rising water or falling water color.  A horizontal line in the MLLW color represents the present level relative to the maximum and minimum extremes of this tide cycle.  Preferences - System options select when the icon is shown and it's appearance.  The style of the icon can be changed by right clicking the icon and selecting the style from the context menu.

When the icon is in the tooltray, a single left click will alternately show and hide the WXTide32 main display.  Hover the mouse over the icon and a tooltip appears with the next tidal event, the hours and minutes to that event, and the name of the station.  Tooltips are limited to 63 characters so long station names may be truncated.

  Text Output
 Text outputs appear in a separate text window and can show daily tides, a monthly tide calendar, incremental tides or other information or warning messages.  The text output window can be moved and resized with the mouse and the contents can be printed at any time by selecting Print from the main window menu.  The font used in the text window can be changed from the colors menu.  For unattended batch processing, all output to the text window can be re-directed to a disk file by using the -textfile command line switch.

When any of the text tide modes are selected, a Text Tide Options menu appears that allows modifying the options for the output. When OK is pressed, the text tide selected will be output to the text window.

  Daily Tides format
The daily tides (key "T") output shows the tides (or currents) for up to 99 days starting at any time in the database.  The various elements shown can include sun/moon rise/set times, moon phases, and mark level crossings. All options can be set from the Preferences menu.  Daily tides output can be initiated for unattended batch processing by using the -text command line switch.  The  -csv switch can be used to change the output for spreadsheet input.  Following is a sample daily tides list:

Gandy Bridge Marina
Units are feet

Monday 1998-08-10
Sunrise  6:58 AM EDT, Sunset  8:13 PM EDT
Moonset  9:31 AM EDT, Moonrise 10:16 PM EDT
  High Tide:   6:51 AM EDT   2.89
   Low Tide:  12:07 PM EDT   1.99
  High Tide:   6:10 PM EDT   3.58

Tuesday 1998-08-11
Sunrise  6:58 AM EDT, Sunset  8:12 PM EDT
Moonset 10:34 AM EDT, Moonrise 10:58 PM EDT
   Low Tide:   1:09 AM EDT   1.35
  High Tide:   7:22 AM EDT   3.02
   Low Tide:   1:05 PM EDT   1.86
  High Tide:   7:08 PM EDT   3.37

  Calendar format
The monthly calendar (key "C") presents the tides (or currents) for an entire month starting at any date in the database.  The format has been condensed somewhat to allow most calendars to be displayed on a single page.  If the mark level is set or the month spans 6 weeks, two pages may be required.  Starting with version 2.3, moon phase changes are also shown to the left of the dates on which they occur.  They are coded as: New = new moon, FQtr = first quarter moon, Full = full moon, and LQtr = last quarter moon.  The starting date can be changed from the preferences menu or by the graph mode time scroll bar.  Calendar output be initiated for unattended batch processing by using the -calen command line switch.  A sample calendar follows:

Gandy Bridge Marina
Units are feet
Initial Time Zone is EDT

  Sunday     Monday    Tuesday   Wednesday   Thursday   Friday     Saturday

   07-26      07-27      07-28      07-29      07-30   FQtr 07-31    08-01
L0052  1.1 L0123  1.3 L0155  1.4 L0228  1.6 L0301  1.8 L0337  2.0 L0418  2.2
H0729  2.7 H0752  2.8 H0817  2.9 H0847  3.0 H0920  3.0 H0958  3.1 H1042  3.2
L1158  2.2 L1249  2.1 L1344  2.1 L1444  2.0 L1553  2.0 L1709  1.9 L1828  1.7

           .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .

FQtr 08-30    08-31      09-01      09-02      09-03      09-04      09-05
L0312  2.4 H0043  2.6 H0235  2.7 H0325  2.7 H0355  2.8 H0418  2.8 H0439  2.9
H0934  3.3 L0406  2.5 L0535  2.6 L0654  2.6 L0755  2.5 L0847  2.3 L0935  2.2
L1740  1.7 H1034  3.3 H1145  3.3 H1255  3.4 H1356  3.6 H1449  3.7 H1539  3.7
           L1857  1.6 L2002  1.5 L2054  1.3 L2137  1.2 L2215  1.2 L2250  1.3

The first letter in each calendar entry indicates the type of tide event:
F - Max flood (current stations only)
E - Max ebb  (current stations only)
S - Slack current  (current stations only)
R - Rising across -mark level (tide stations only)
F - Falling across -mark level (tide stations only)
H - High tide (tide stations only)
L - Low tide (tide stations only)

  Incremental Tide format
Incremental tides (key "I") shows the tide (or current) levels at fixed intervals over a given period. Each day starts with a blank line and has the date appended.  The format of the time and date as well the interval and span can be set from the Preferences menu.  Incremental tides can be initiated for unattended batch processing with the -incremental command line switch.  The  -csv switch can be used to change the output for spreadsheet input.  A sample incremental tides output follows:

St. Petersburg, Florida
Units are feet

  1.06 12:00 AM EDT 1998-09-07
  1.47 1:00 AM EDT
  1.81 2:00 AM EDT
  1.99 3:00 AM EDT
  1.97 4:00 AM EDT
  1.78 5:00 AM EDT
  1.48 6:00 AM EDT

## Preferences Menu

The preferences menu allows virtually all of the switches and options of the program to be changed.  Preferences are presented in a tabbed interface format to differentiate option usage.  When settings are changed on this or other menus, you have the option to save when the program is exited.

When help is started from the preferences menu, the active tab will be the Mode-specific help related to the current display mode.

The options on the preferences menu are divided into 3 groups on 6 tabs:
System preferences         Global settings including timezone to display
Colors & Fonts preferences     Colors and fonts
Mode-specific preferences     One tab each for Realtime, Graph, Overview and Clock modes

## Preferences - System

Options that can be changed from the System preference tab are global to all display modes and system operation.

 Unit conversions group:
 Convert tide levels
This option allows tide height units displayed on the graphics screen and text output to be always shown in feet or meters.  If unchecked, the base station units will be shown.
 Convert depths to Feet
This option allows the units displayed on the graphics screen and text output to be converted to feet automatically. (Command line switch -units [ft])
 Convert depths to Meters
This option allows the units displayed on the graphics screen and text output to be converted to meters automatically. (Command line switch -units [m])
  Convert Knots^2 to Kts
When checked and a current station with hydraulic currents is selected then those currents which are normally displayed as Knots^2 (Knots squared) will automatically be converted to Knots.  (Command line switch -autokt)

 Display timezone & date format group:
 Local - Timezone
When checked, times will be shown in the timezone local to the PC the program is running on. This option results from turning off the -tz, -utc, and -loctz options.
 UTC - Timezone
When checked, all times will be shown in UTC.  Otherwise, times shown will be local. (Command line switch -utc)
 Remote station - Timezone
When checked, times will be shown in the timezone of the tide station being viewed.  While Reference stations have full timezone descriptors, secondary stations only have Meridian information (fixed hours east or west of GMT) and no Daylight Savings Time.  Because of this, secondary stations will display as fixed offset from GMT. (Command line switch -loctz)
 Fixed tz - Timezone
When checked, times will be shown in the timezone selected in the drop-down box.  For further information, please see the Timezone section. (Command line switch -tz)

 Escape key action group:
 Do nothing
This option disables special processing of the Escape key in the main window. (Command line switch -onesc 0 )
 Minimize program
The program will minimize when the Escape key is pressed in the main window. (Command line switch -onesc 1 )
 Exit program
The program will exit when the Escape key is pressed in the main window. (Command line switch -onesc 2 )

 Tooltray tide icon group:
 Show tooltray Icon
This option defines when the real-time tide state icon tooltray icon is shown in the tooltray. When the program is minimized to an icon in the tooltray, left clicking on that icon will restore the program.  Right clicking the icon brings up a context menu from which you can set the display style of the icon.  (Command line switch -tooltray N)
 Always show tooltray icon
This option will cause the realtime tide icon to always be displayed in the tooltray. (Command line switch -tooltray 2 )
 When minimized show tooltray icon
This option will cause the realtime tide icon to only be displayed in the tooltray when the program is minimized.  (Command line switch -tooltray 1 )

 Station map cues group:
 Popup station names
When checked, as the mouse is moved across the station map the name of the station under the mouse will pop up.  (Command line switch -mapcues N)
 Hover delay (400ms)
When checked, the station name will pop up when the mouse hovers over a station for at least 400ms (about ½ second).  When the popup appears, focus remains on the Station Location menu selector list.  (Command line switch -mapcues 1)
 Fast (no delay)
When checked, station names will pop up immediately as the mouse passes over stations.  When a popup appears, focus remains in the Station map.  (Command line switch -mapcues 2)

 Main program group:
 Auto save settings
When checked, all changed options including window placement and sizes will automatically be saved each time options are changed.  When unchecked, you will be prompted to save the settings on program exit whenever options or window sizes or positions have change. (Command line switch -autosave)
 Only allow one instance
When checked, only a single copy of the program will be allowed to run.  (Command line switch -onlyone)
 Max recent entries
This option changes how many recent tide stations will be listed (and selectable) from the File menu.  The value ranges from 0-9. When set to 0, no history is shown. (Command line switch -maxmru N)
 Subproc
This switch specifies the algorithm used to apply time and height adjustments for secondary station processing.  This value is initially set to 1 for slower but more accurate processing. (Command line switch -subproc N)

N=0: (Fast) Legacy processing - offsets are NOT accurately applied;
N=1: (NOAA) The default - slower, more extensive processing that closely approximates NOAA tide predictions;
N=2: Same as NOAA but with alternate height multiplier processing.  The standard NOAA corrections apply the multiplier to the gross tide after DATUM is added.  This causes large excursions where the reference station has significant DATUM values.  Other documentation shows that multipliers should only be applied to the tide excursion, then DATUM added after the multiply.

-subproc 1 processing: Secondary height = ((DATUM + Reference height) * secondary height multiplier) + secondary height offset.
-subproc 2 processing: Secondary height = DATUM + (Reference height * secondary height multiplier) + secondary height offset.

## Preferences - Colors and Fonts

The Colors Menu sets the colors of the various items on the main graphics screen and the fonts used for the main and text windows.  The following options are available:
 Day BkGround
The background during daytime hours. (Command line switch -bgday)
 Night BkGround
The background during nighttime hours. (Command line switch -bgnite)
 Rising Water
For tidal stations: all water levels above the station datum.  For current stations: all current speeds faster than the station datum. (Command line switch -fgrise)
 Falling Water
For tidal stations: all water levels below the station datum.  For current stations: all current speeds slower than the station datum. (Command line switch -fgfall)
 MLLW
The horizontal line showing the station Mean Lower Low Water. (Command line switch -fgmllw)
 Middle
The horizontal line showing the station datum. (Command line switch -fgmiddle)
 Mark
The horizontal line showing the currently set mark level. (Command line switch -fgmark)
 Text Color
The color of all text on the main graph window. (Command line switch -fgtext)
  Main Font…
This button allows the font of the text on the main graphic screen to be changed.  Only the font face and size are used, the style (regular, bold, etc.) are not used or saved.  The default font is MS Sans Serif, 8 pt.
 Text Font…
This button allows the font used in the text window to be changed.  Only the font face and size are used, the style (regular, bold, etc.) are not saved.  The default font is Courier, 10 pt.
 Tide Stations
Sets the color of the dots for tide station locations on the Station Locator World Map. (Command line switch -fgmapdot)
 Current Stations
Sets the color of the dots for current station locations on the Station Locator World Map. (Command line switch -fgcurdot)

## Preferences - Mode specific

Mode specific options are shown on tabs dedicated to each display mode, there is one preferences tab for each display mode.  While all settings are described below, only the options pertinent to a given mode are displayed on the tab.

The options on the preferences menu are divided into 3 groups:
What to show group
How to show group
Time & date format group

  What to show group:
 Present Time
In the Realtime mode, shows the current time and (optionally) the level at that time.  In the Graph mode, the display will center about the current time rather than starting at the current time. (Command line switch -now)
 Levels
For all graphics modes, when checked, the times shown will have the level (or speed) appended along with the units of measurement. (Command line switch -showlevels)
 Mean Tide
When checked, a horizontal line is shown representing the Datum level for the station. (Command line switch -middle)
 Mean Lower Low Water
When checked, a horizontal line is shown representing the MLLW . (Command line switch -mllw)
  Mark level
When checked, a horizontal line is shown representing the mark level set in the edit box to the right.  Mark level is initially set to 0.0 for current stations so that slack water will be an "event".  For tide stations, the mark level might be set to any level of interest, for example: the draft of your vessel. (Command line switch -mark [N.N])
 Moon phases
When checked, the changes of moon phases are shown on the main graphics screen positioned at the time at which the change occurs. Since the moon only changes phase every 7 days or so, don't expect to see them very often. (Command line switch -moon )
 Line Graph
When checked, the graphics screens will show only a line following the curve of the tide or current.  When unchecked, the area will be filled. (Command line switch -nofill)
 Scrollbar time
When checked, the Graph mode will show a scroll bar to allow moving the tide prediction time back and forth easily.  (Command line switch -scrollbar)
 Show 1 date per day
When checked, the Graph mode will only show the date for tide times once per day.  This is used to remove redundant information.  (Command line switch -onedate)
 Caption with station name
When checked, the name of the current station will be displayed across the top of the main graphics window. (Command line switch -caption)

  How to show group:
 Show depth and time marks
When checked, the lines and marks grouped and individually selected in that section will be enabled.  (Command line switch -nolines)
 Label Heights
When checked, the height (or speed) divisions on the vertical edge of the main graphics screen have the units shown. (Command line switch -hinc)
 Label Hours
When checked, the time divisions on the bottom edge of the main graphics screen are annotated with hours. (Command line switch -tinc)
 Align time marks with hours, realtime
When checked, the time marks on the bottom of the main graphics screen will be aligned with real time hours.  When not checked, the hour marks will be aligned relative to the current time (e.g. +1 hours, -1hour, etc.). (Command line switch -calib)
 Depth lines
When checked and in the graph mode, depth lines will be drawn across the tide or current display.  The on top option (below) controls if the depth lines are drawn behind or in front of the display. (Command line switch -depthlines)
 ..on top
When checked and Depth lines (above) is set and in the graph mode, depth lines will be shown on top of the tide or current display. (Command line switch -toplines)
 Alternate times
When checked and in graph mode, tide times will alternate with high tide times above lows. Command line switch -stagger)
 ..float on tide
When checked and Alternate times (above) is set and in graph mode, tide times will alternate with high times floating above the high tide point and low tide times floating below the low point. Command line switch -staggerfloat)
 Horizontal aspect
This option can be used to control the aspect ratio of the graphing in the Realtime and Graph modes.  Values greater than 1.0 stretch the display out (fewer tides per display), while values between 0 and 1 scrunch it up (more tides per display).  With judicious use of small fonts, the skinny time and stretch factors of .2 to .3, 6-8 days of tides can be displayed and still be readable.  (Command line switch -gstretch N.N)

  Time & date format group:
 Add weekday name to dates
When checked, the abbreviated day name will be shown with the dates.  Command line switch -weekday)
 Display time in 24 Hr format
When checked, times will be shown as 24 hour clock times, i.e. 9:32 PM will be 17:32.  This reduces the length of text on the main graph screen to reduce clutter.  Command line switch -24)
 Full - Time & date format
When checked, all times and dates will include the timezone and year.  This option results from turning off the -thin), and -skinny options.
 Omit year & tz - Time & date format
When checked, times and dates shown will not have the time zone or year.  This reduces the length of text on the main graph screen to reduce clutter.  (Command line switch -thin)
 Short - Time & date format
When checked, times will be shown in 24 hour format (no colon or timezone) and years will not be shown with dates.  This REALLY reduces the length of text on the main graph screen to reduce clutter.  (Command line switch -skinny)

## Station Locator Menu

The station locator is used to interactively select a station for which to compute tides or currents.

A common question is "I see stations with names of something (2) and something (3) or something (t).  How do I know which station to choose?" When a station name ends in (2) or (3) it means there are more than one set of data for the same station.  The station with no number is the one believed to be accurate.  Of course, if you have problems matching local tide predictions, try one of the other ones.  Stations ending in (t) or (c) are subordinate stations; they get the tide at a reference station (T) or (C), then apply corrections in time and level to compute the tide at the subordinate station.  When both a reference and subordinate station exist for the same point, the reference station is usually more accurate.

Station list     shows the stations matching criteria.
Station information box     describes the station highlighted in the station list.
Include in station list group     sets criteria to include in the station list.
Sort station list group     determines in what order stations will be shown.
Station Locator Map     allows station selection by clicking on a world map.

  Station information box
The box in the upper left corner of the station locator menu shows information about the station currently highlighted in the station list such as the station name, location, meridian (distance in hours from GMT), the region and country and state to which that station has been assigned, and the distance and heading from the presently selected station (or Lat/Lon point).  For reference stations, the name of the harmonic file is also displayed.  For secondary stations, the information includes the reference station and the time and level offsets from that reference station.  The information also includes the distance and heading from the presently selected station (or Lat/Lon point).

  Station List
This shows a list of stations matching the include criteria and is presented in sort list options order.  Stations in the list can be browsed through by using the up and down arrows, the PgUp and PgDn and Home and End keys, or by clicking on a station or the scroll bars.  The currently highlighted station is described in the station information box.  When the Location menu is first entered, the currently selected station is highlighted.  As include criteria or sort options are changed, the list is updated automatically to reflect those changes.

  Include in station list group:
The controls in the include in station list group set the criteria used to determine whether stations are a candidate for display in the station list.
 Reference stations (T,C)
When checked, the station list will include stations for which a full harmonic data set is available.  These stations will be the most accurate.  When unchecked, only secondary stations will be shown.
 Subordinate stations (t,c)
When checked, the station list will include stations for which time and/or level offsets are applied to a given reference station to compute the tidal values for the selected station.  When unchecked, only reference stations will be shown.
 User stations (U,u)
When checked, the station list will include stations which have been entered by the user.  When unchecked, only non-user entered stations will be shown.
 Tide level stations (T,t, U)
When checked, tidal stations will be shown in the station list.  When unchecked, only current stations will be shown.
 Current stations (C,c, u)
When checked, current stations will be shown in the station list.  When unchecked, only tidal level stations will be shown.
 Only stations in Region:
This check box and the companion pull down box allow the station list to be shortened to only stations that have been indexed as belonging to a given region.  If the *all* region is selected or if the box is unchecked, then all regions will be included in the station list.  When the drop down box is used, the Country and State settings may also change to maintain consistency.
 Only stations in Country:
This check box and the companion pull down box allow the station list to be shortened to only stations that have been indexed as belonging to a given country.  If the *all* country is selected or if the box is unchecked, then all countries will be included in the station list. When the drop down box is used, the Region and State settings may also change to maintain consistency.
 Only stations in State:
This check box and the companion pull down box allow the station list to be shortened to only stations that have been indexed as belonging to a given state.  If the *all* state is selected or if the box is unchecked, then all states will be included in the station list. When the drop down box is used, the Region and Country settings may also change to maintain consistency.
 Exclude non-TCD stations:
This check box will limit the display to only those stations in a binary TCD harmonic file or user stations based on TCD file reference stations.  For more information about TCD files, please see the Files section.

  Sort station list group:
The controls in the Sort station list group determine in what order the stations matching the criteria above will be presented.
 None
When this option is selected, the stations will appear "as they come" from the index file.  This is also the only mode where the information lines seperating logical areas for secondary stations shows in the station list.
 Alphabetically
This option sorts the stations in the list in alphabetical order.  No information lines appear in this mode.
 Nearest 100 to position:
This option sorts the station list to show nearest to farthest from the latitude and logitude of the point specified below.  This mode is automatically activated when the station locator map is left clicked to find stations around a point.

 Lon (+E) D.MMmm:
 Lat (+N) D.MMmm:
These two boxes specify a point in longitude and latitude.  The format is D.MMm where D is degrees and MMm is minutes and decimal minutes.  Longitude is positive for East, negative for West. Latitude is positive for North, negative for South.  For example, to specify a point at 122° 23.45' West, 38° 57.89' North, you would enter the Lon: field to -122.2345 and the Lat: field to 38.5789.
Note: When a value is changed in either of these boxes and you tab or click out of the box, a Nearest 100 to position sort to that location will be automatically performed.

  Station Locator Map
The station locator map is shown when the Station Locator Menu is displayed and the Map box is checked.  It initially shows a map of the world with the currently highlighted station or list of stations shown as dot(s) on the map.  As station list criteria or sort options are changed, the map is updated to show ALL stations in the station list.  The map window can be resized and moved like a normal window and supports left and right mouse buttons.  The zoom factor of the map is remembered across program starts.  Each time the station map is opened, the map is zoomed in on the Locator menu initial station using the last zoom factor.

The type of map displayed can be the bitmap world map included with the program, or high detail maps using World Vector Shoreline (WVS) map data that allows zooming in to virtually any shoreline in the world. See the Files section for details about how to use WVS map files.

When WVS files are used and the map has been zoomed in, grid lines appear.  The program attempts to show 2 or 3 grid lines per axis to give an idea of location and scale.  The grid is enabled by default but can be turned off by using the -mapgrid switch.  Lines of Latitude (marked N or S) always have a scale of 1 Degree = 60 NM (Nautical Miles).  One minute of Latitude is 1 NM.  That scale conversion is always accurate for lines of Latitude.  Lines of Longitude (marked W or E) only match that scale at the equator.

When the Station Map window has focus, pressing the F1 help key will bring up this help section.
 Station Map Pop-ups
As the mouse moves over points on the map that have stations, a pop-up appears with the name of the station at that point.  Only stations that match the station listing criteria selected on the Station Locator Menu will be displayed.  The exception is that Region, Country, and State selections are ignored.  If you find the pop-ups distracting or it slows the computer too much, or you want to try the blazingly fast mode, this feature can be controlled using the -mapcues switch.

During the time the left or right mouse buttons are pressed, a pop-up with the longitude and Latitude of the point under the mouse appears and remains displayed for as long as the button is pressed.  If the shift key is held down while the left or right buttons are pressed, they will not cause zooming.

Note: At extreme magnifications, the mouse position may not exactly match the dots representing the stations and the pop-up for the station name.
 Left mouse button
When the left mouse button is clicked at a point on the map, the 100 stations nearest to that point are shown on the map and in the station list and the map will zoom in and center on that point.  Clicking again with the left mouse button will cause the map to zoom in and recenter until it is a maximum of 4 times normal size.  When using WVS map files, the maximum zoom level is increased to 12.  Furthur clicks will pan the map centered around the point clicked.  If the Shift key is held down while the button is pressed, the map will not zoom.  This allows the user to look for specific Lon/Lat data without zooming in or out.
 Right mouse button
When the right mouse button is clicked anywhere on the map, the map will zoom out one level until the map is it's original size.  If the Shift key is held down while the button is pressed, the map will not zoom out.  This allows the user to look for specific Lon/Lat data without zooming in or out.

## Text Tide Options Menu

This menu allows the options specific to text tide outputs to be set.  When a Daily Tides, Calendar, or Incremental tide is selected, this menu appears so options can be changed before output begins.
 Show Sun/moon times
When checked, the times of sunrise, sunset, moonrise and moonset will be shown in daily tides (text) output.  The moon rise and set times are useful for those sailors of us (like my wife) who don't like standing moonless night watches.  The rise and set times are based on the Latitude and Longitude of the station currently in use.  (Command line switch -sunmoon)
 Tide step (1-1440 mins)
This option sets the step interval for incremental tides.  It is specified in minutes and can range from 1 minute to 12 hours.  (Command line switch -incremental)
 Length (1-99 days)
This option sets the number of days of tides that will be listed when List Tides is selected. (Command line switch -numdays)
 Months (1-24)
This option sets the number of months will be listed when Calendar is selected. (Command line switch -nummonths)
 Start date
This option brings up the Date Picker control to set the starting date for tide output (graph mode or text tides). Normally the output starts at the current time but this option lets you change that date to any valid date that is defined in the harmonic file.  If the time is changed by the use of the time scroll bar, this entry will reflect the new start time.  This value is not saved in the configuration file.  Command line switch -gstart)

## Custom Station Menu

This menu allows a custom tide or current station to be defined and is the interface to the User Station Manager.  The User Station Manager maintains a set of user defined secondary stations in a file named userfile.idx.  Each entry in the user station list has all of the secondary station data such as the reference station and offsets from that reference station, sort region and position, but also includes a specific timezone selected by the user for that station.  User file entries can be added, deleted and updated and existing stations can be easily copied to make small changes.  A backup file is made each time the user station file is saved

There are two requirements to being able to generate custom stations.  First, the reference station from which the custom station will relate must be present in the Harmonics data set as a reference station.  This means that the station shows up in the station list on the Station Location menu with a (T) or (C) following the name.  Next, the time offsets and tide height multipliers and/or offsets from the reference station must be determined.  These values can often be obtained from local sources like fishing shops or marinas or from publications.
Steps to create a custom station
1) Go to the Station Location menu and select the reference station you will use.
2) Go to this User Station Manager menu.
3) Enter the name for your new custom station.
4) Optional: Change Timezone, Lon, Lat, Region, Country and State.
5) Enter the tide time and/or level differences.
6) Select the action as Update.
7) Press OK.
General - This station name
The station name can be anything that describes the station (including spaces) and, if saved to config file, will be the default name for the configuration file.  If the current station is not a user entry, the station name is initially preceded by "Copy of" to differentiate the user station from existing entries.
General - Timezone
This field determines the timezone associated with the station when Timezone:Station is selected on the preferences menu.
Location - Lat/Lon
The Latitude and Longitude values are optional and control the position of the station on the map and distance computations on the Station Location menu.  The format is D.MMmm where D is degrees and MMmm is minutes and decimal minutes.  Longitude is positive for East, negative for West. Latitude is positive for North, negative for South.
Location - Region, Country and State
These optional fields control where the station appears in the sort order on the Station Location menu.
Tide Differences
These values are required and really are the sole reason for the Custom Station Menu.  Note that the level values must be entered in feet.
Action - Update user station file
This default action will write the defined custom station to the user station file.  If the station name is the same as an existing user station, that station will be updated.  If unique, a new entry will be added making it easy to copy an existing station.
Action -remove
The remove option allows the station named to be deleted from the user station file.  This option can only be selected if the station name matches an existing user station and the Update user station file option is checked.
Action - Display only
This option can be used to display the custom station the way it would be shown.  This might be useful when attempting to determine unknown values to match observed differences.
Action - Save to config file
This is a legacy option used to generate single custom station entries. When OK is pressed, the entries will be validated and you will be sent to the Save As menu.

## Configuration file operations

WXTide32 options can be saved to, and loaded from, configuration files.  Files for use with the program end in .WXT or .CFG.     The choices in configuration file use are: Save, Save As, and Load.  The Save menu option will be disabled (grayed out) if no changes have occurred.  When using the Save As command, long files names can be used with imbedded spaces.
Note: When entering or changing a file name on the Save As menu, you should leave off the period and file extension.  The file type ".WXT" will be appended automatically.

## Main graphics screen

Try looking here first for answers to your questions. I have included the most often asked ones but if you don't find it, try sending me (support@wxtide32.com) an email. Be sure to include "WXTide32" in the subject line to get past any spam filters. Be warned that I am often extremely slow in responding though.

When I move the cursor over the station map, why does the Station Locator window hide the map?
The map cues switch is set to Hover delay by default and, after displaying the name of the station under the cursor, focus is returned to the Station Locator menu.  On the Preferences System tab, setting Station map cues to Fast will keep that from happening.

How do I get the program to start full screen or minimized?
Find the shortcut for WXTide32 then right click it and select Properties from the pop-up menu.  On the line that says Run: choose either Minimized or Maximized then OK.

Why does the display redraw 2-3 times when changing modes if WXTide32 display windows are maximized?
The Windows operating system expects windows to have a fixed size in normal display mode (the window is neither minimized nor maximized).  Each WXTide32 display mode has different normal display window sizes and positions so things start to get confusing.  The sequencing of window drawing ensures that states and parameters for the program and the Windows operating system agree.  If you find the redrawing objectionable and you want to always show large display windows, do not use maximized mode.  Instead resize the normal display window for each mode by dragging the corners to slightly less than full screen then allow the configuration to be saved.

I pick Scarborough (in England) but when I restart WXTide32 why does Scarborough, Tobago come up instead?
The problem is that many stations in the database have the same names.  When it starts, the program uses the first one that matches which may not be the one you expect.  The easiest way around this problem is to generate a Custom Station with a unique name.  In the case of Scarborough, England, first choose the correct Scarborough location from the Location menu then go to File->User Station. You will see all the info for that station already filled in. Change the name of that station to Scarborough, England and save it. That will make a duplicate of the original station but with a unique name that will not be confused with other ones.

I see stations with names ending in (2) or (3) or (t).  How do I know which one to choose?
When a station name ends in (2) or (3) it means there are more than one set of data for the same station.  The station with no number is the one believed to be accurate.  Of course, if you have problems matching local tide predictions, try one of the other ones.  Stations ending in (t) or (c) are subordinate stations; they get the tide at a reference station (T) or (C), then apply corrections in time and level to compute the tide at the subordinate station.  When both a reference and subordinate station exist for the same point, the reference station is usually more accurate.

What does WXTide32 stand for and how do you pronounce it?
The "W" is for Windows, "Xtide" is the name of the UNIX program it is based on, and 32 stands for 32 bit Windows versions only.  Back when I began programming WXTide32, 16-bit Windows and DOS were still common so the 32 was supposed to indicate Windows 95/NT+. As for how to say WXTide32, I say it like Wicks - Tide - thirty-two, all run together.

Why is WXTide32 showing me the wrong time?
WXTide32 uses the time maintained by your PC for all tide computations. To work properly, your computer's time and date and timezone must be set correctly. To check the timezone, right click on the clock in the tool tray (usually in the bottom right of your screen), select Adjust Date/Time, then select the Timezone tab.

How do I set up a custom secondary station?
To set up a custom secondary station you must have the name of a reference station and a set of adjustment values that define the tide differences at the secondary station.  Reference stations are shown in the station location list with a (T) or (C) at the end of the name.  To this reference station, a set of time and level offset adjustments are applied. With this information, you can set up a custom station by following the steps on the Custom Station menu.

Details on what the Custom Station menu does
If you insist on doing it yourself, here are the variables used in defining a custom secondary station:

-location "Name of reference station"
-htoff Sets the high tide offset (+- feet) and/or ratio (*x.x).
-ltoff Sets the low tide offset (+- feet) and/or ratio (*x.x).
-httoff Sets the high tide time offset (+-HH:MM).
-lttoff Sets the low tide time offset (+-HH:MM).
-custname Sets the name for the custom station.

For example, the command line switches for Gandy Bridge Marina might be:
-location "St. Petersburg, Florida" -htoff *1.3 -ltoff *1.1 -httoff +1:32 -lttoff +1:34 -custname "Gandy Bridge Marina"

See the next topic for how these settings can be incorporated into a single click shortcut.

How do I set up a program shortcut for a custom station?
1. Generate a new desktop shortcut by finding WXTide32.exe in Explorer then dragging the file onto the desktop. Change the name of the new shortcut to something meaningful for the station you are about to set up.
2. Right click on the shortcut and select "Properties" from the pop-up list.
3. Click on the Shortcut tab.
4. The line marked "Target:" will be highlighted.
5. On this line, after "...\WXTide32.exe" add any custom settings you want set when you double click that shortcut. For example, one of my shortcut command lines reads:
C:\Program Files\WXTide32\WXTide32.exe -location "Safety Harbor" -keepindex -nowarn -hairy -skinny
or, instead of command line switches, just enter the name of a configuration file that has the options you want, either one you made or one you saved from within the program.
C:\Program Files\WXTide32\WXTide32.exe "my config file.wxt"
6. Click "OK" to save the settings.

Can I set up a custom reference station?
Sorry, but you really can't do that.

Why do the currents for some stations show units as Knots^2 or Kt^2?
Knots squared is the result in computing hydraulic currents. Note that only the current is squared, not the datum, so you can't just take the square root to get the actual current speed in knots.  WXTide32 has an option to automatically convert knots^2 to knots.

Is this Dave Flater's program or yours?
WXTide32 is a windows port of Dave Flater's UNIX program XTide version 1.6.2. Whereas Dave has spent years making XTide work the way he wanted, I only have a few thousand hours into WXTide32 (groan :). My most satisfying contribution has been the station location logic with the clickable and zooming station locator map. That is in addition to all of the work needed to convert the base version of XTide to run under Windows 9x/NT. I took on this project because my wife and I are sailing cruisers and I didn't want to pay $1000 for worldwide tidal data for the Windows tide programs that are available now. While the DOS tide program we used while cruising (the excellent Tides 2.4 by Hans Pieper) worked fine, I wanted a more visual and hopefully more friendly interface, not to mention an extremely attractive price.

Why don't you charge for the program?
Since the source code for XTide has been made available for free, I have decided to continue that tradition. Besides, I figured that not all cruisers or other outdoors people may be able to spend the money for one of the fancy commercial packages. None of this means that I would return money if someone wanted to send us some, however :)

Did you know the Galapagos are owned by Ecuador?
Yes, I knew that but decided to make all detached islands autonomous rather than trying to determine ownership for all islands. In fact, I wanted to just make "North Cold" and "South Cold" regions for all those areas that were outside of about 60 degrees but my wife vetoed that since she felt some people who actually like cold weather might be offended.

Is there any other information about the UNIX version XTide?
Sure, try Dave Flater's XTide (http://www.flaterco.com/xtide/) web site. He has totally rewritten XTide in C++ since the base version I used for WXTide32. His new version is packed with new features and works great on UNIX web servers in case you want that function.

Is there a version for the Mac?
No, and I don't plan on doing one.

Why does WXTide32 keep asking if I want to save options when I exit?
Set the Auto-save settings option on the Preferences menu and WXTide32 will always start the next session the way it was when last run.

## Command Line Switches

Every attempt has been made to put control of the useful switches on various menus in the program.  These switches are all saved in configuration file(s) so there will be little need for the user to have to manually set options using command line switches.

For those of you who want to know the details, or want to control WXTide32 from external programs, the following sections describe each switch and the function it performs.
Switch context - Global vs Mode Unique
Some configuration switches are global; others are display mode unique.  Each display mode Clock, Realtime, Graph, and Overview, has an independent set of controls saved as part of that mode.  The same mode specific switch can be set uniquely for each mode.  The mode unique switches are: -24, -calib, -caption, -depthlines, -gstretch, -hinc, -mark, -middle, -mllw, -moon, -nofill, -nolines, -now, -onedate, -scrollbar, -showlevels, -skinny, -stagger, -staggerfloat, -thin, -tinc, -toplines, and -weekday.  All other switches are global and will affect all display modes.
Command Line switch parsing order
Configuration switch processing is performed in the following order:
1) Config file using -config command line switch
2) Default WXTide32.cfg if not overriden by -config switch
3) Any other command line switches

Command line and config file line arguments are parsed from left to right.  For display mode specific switches, the display mode can be given followed by the attributes for that mode.  The last display mode is the one in which the program will start.

For example, consider the following invocation line:
wxtide32.exe -graph -gstretch .8 -overview -gstretch .1

Wxtide32 will first apply the switches in the default configuration file wxtide32.cfg.  It will then set the Graph display mode horizontal stretch factor to 0.8 and then set the Overview display mode stretch factor to 0.1. The program will start in Overview mode since that is the last mode parsed.
Command line switch overrides
Switches are either TRUE/FALSE logicals or have a value.  Switches with values can be changed at will - the last value seen in the parsing order will be the one used by the program.  Switches that are TRUE/FALSE are set TRUE by default when the switch is parsed.  To reset a TRUE/FALSE switch that may have been set TRUE earlier in the parsing order, use the switch name followed by 0.  I.e.  If the switch "-autosave" appears in the config file, auto parameter saving is enabled (TRUE).  To override that config file entry, on the command line you can use "-autosave 0" to disable the option.

More example command lines
wxtide32.exe -overview -caption -gstart 2005:06:30:00:00 -bmp "050630 overview.bmp" -nowarn

wxtide32.exe -config "d:\web site\calendar config.wxt" -gstart 2005:06:30:00:00 -textfile "June 05 Calendar.txt" -nowarn -calen

wxtide32.exe -config "d:\web site\finder config.wxt" -nearest -122.290 37.510 -graph

 Command Line Switches by Category
Graphic display mode:    -hairy, -graph, -overview
Text mode:    -banner, -calen, -check, -help, -incremental, -list, -numdays, -nummonths, -ps, -raw, -stats, -test, -text, -textascii, -version
Content adjustment:    -calib, -depthlines, -gstretch, -hinc, -mark, -middle, -mllw, -moon, -nofill, -nolines, -now, -onedate, -scrollbar, -showlevels, -stagger, -staggerfloat, -sunmoon, -tinc, -toplines
Tide adjustment:    -hloff, -htoff, -lloff, -ltoff
Time adjustment:    -24, -datemdy, -loctz, -skinny, -thin, -tz, -utc, -uutc, -weekday
Color adjustment:    -bgday, -bgnite, -fgcurdot, -fgfall, -fgmark, -fgmapdot, -fgmiddle, -fgmllw, -fgrise, -fgtext
System and conversion:    -autokt, -autosave, -caption, -config, -cur, -custname, -hfile, -iconstyle, -indexfile, -location, -mapcues, -mapgrid, -mapmpy, -maxmru, -onesc, -onlyone, -onlytcd, -subproc, -tooltray, -units, -userfile
Unattended processing:    -append, -bmp, -csv, -textfile, -nowarn, -nearest, -gstart

 Command Line Switches Alphabetized
  -24 (Unique)
This option will display all times in a 24 hour format.  For example, 7:52 PM would be 19:52.
  -append
This option appends the string "- WXTide32" to the station name in the window title for the main graphics page. This can be used by external programs to determine the handle of the main program. This option is not saved and must be specified each time the program is started.
  -autokt
Auto convert knots^2 (hydraulic currents) to knots.
  -autosave
Save changed options and window positions automatically.
  -banner
This option produces a sideways ASCII tide graph, which is mainly for sending to dot matrix printers that use continuous printer paper.  The length of the output is controlled by -text .
  -bgday color
Change the background color for daylight hours.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -bgnite color
Change the background color for nighttime hours.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -bmp "filename"
This starts the main graphics window, then writes a Bitmap picture representation of that window to the drive:\path\filename specified.  This function will auto-exit when complete.  If "filename does not end in ".bmp" then it is appended automatically.  This option is not saved and must be specified each time the program is started.
  -calen
This option generates a calendar showing a month of tide predictions.  It can be used with the -textfile switch to allow unattended batch processing.
  -calib (Unique)
This option is useful in clock mode only. When -hairy has been specified (see below), the hourly tic marks are synchronized with the current time. This option forces the tic marks to be calibrated to the start of the hour.
  -caption (Unique)
This option is used to place the station name across the top line of the graphic screen. All other information moves down one line.
  -check year
This option can be used to check for errors in the equilibrium arguments specified in the harmonics database. A four-digit year argument must be specified. For example: -check 1996
  -config "filename"
This option causes the specified configuration file to be read.
  -csv
This switch can only be used on the command line with the -text, and -incremental switches.  It alters the text output to a comma separated format suitable for input to a spreadsheet.  When active, -text output looks like:
2005,06,22,04,39,3.11,H
2005,06,22,07,41,1.50,F
2005,06,22,10,48,0.33,L
2005,06,22,13,51,1.50,R
The tide event legend letter is the same as that used in the Calendar format

The -incremental csv format looks similar except there are no event legends:
2005,06,07,20,00,1.42
2005,06,07,21,00,0.84
2005,06,07,22,00,0.48
2005,06,07,23,00,0.35
  -cur
This option restricts the location search to data sets for currents only, rather than both tides and currents.
  -custname "name"
Name of custom station, only used with custom station offsets (-htoff, -hloff, -ltoff, -htoff)
  -datemdy
When set, this option dates are shown in the form mm-dd-yyyy rather than yyyy-mm-dd.
  -depthlines (Unique)
This option causes the depth marks in graph mode to show on the graph. The -toplines switch controls if the depth lines are on top or behind the tide display.
  -fgcurdot
Change the color of current station dots on station locator map.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -fgfall color
In clock mode, change the falling tide display from the default green to the specified color. In graph mode, change the color of ebb currents.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -fgmark color
Change the color of the mark line (specified by -mark ) from the default red to the specified color.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -fgmapdot
Change the color of tide station dots on station locator map.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -fgmiddle color
Change the color of the middle line (specified by -middle ) from the default yellow to the specified color.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -fgmllw color
Change the color of the mean lower low water level line (specified by -mllw ) from the default white to the specified color.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -fgrise color
In clock mode, change the rising tide display from the default dark blue to the specified color
This also controls the water level color in graph mode. Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -fgtext color
Change the color of the text from the default black to the specified color.  Colors are entered as rgb:hh/hh/hh (where hh is a 2-byte hexadecimal number).
  -graph
Normally, WXTide32 operates in clock mode. This option generates a graphical representation of the tidal flow for a two day period (which may be adjusted using -gstretch.) Use -graph in conjunction with -text to generate an ASCII text version of the graph.
  -gstart date
This option indicates the starting date and time for the tidal calculations which must be specified in the format YYYY:MM:DD:hh:mm , where YYYY represents the four-digit year, MM represents the month (from 1 to 12), DD represents the day (from 1 to 31), hh represents the hour (from 0 to 23) and mm represents the minute (from 0 to 59).
For example: -gstart 1996:03:15:12:00
  -gstretch value (Unique)
This option is only useful in conjunction with -graph, or -hairy and is used to adjust how stretched out (or compressed) the graph will be when displayed in the window. A value of 2.0 means that with -graph [ -hairy ] the output will be stretched to twice its normal size so that a single day's tidal flow [2 hours ] will be displayed across the window instead of the normal two day flow [4 hours ]. Conversely, a value less than 1.0 will compress the graph showing more information spaced more closely together.  Valid values range from 0.1 to 10.0.  With judicious selection of font size and the -skinny switch, up to 8 days of tides can be display on a page.

When compressing a graph, if the text becomes too crowded, try the -skinny option (discussed below) or resort to text mode or use a smaller font.
  -hairy
This option is useful in clock mode only and activates the Realtime mode. When specified, the standard colored bar is changed to a moving graph showing the tidal curve for an approximately four hour time span. A plus sign ( + ) is displayed in the center of the graph to indicate the current time and current tide elevation.
  -help
Outputs switches and usage to text window.
  -hfile "filename"
The WXTide32 program has a built-in default location for the harmonics database file. This option can be used to override that default by specifying a filename that indicates the fully qualified path to an alternate database.
  -hinc N (Unique)
This option is not useful in text mode. It causes tide elevation labels to be added to the vertical axis of the graph at specified intervals. If N is not specified, a reasonable value will be used. -Hinc is automatically turned on in graph mode.
  -hloff offset and/or *multiplier
This option adjusts the high tide water level by the indicated offset (in feet) and/or multiplier which must be specified as real number(s). This is useful for making minor corrections for geographic locations which do not have their own entries in the harmonics database but must rely on data from a well known nearby location. When both offset and multiplier are specified, they may appear in any order.
  -htoff time
This option adjusts the high tide time by the indicated time which must be specified in the format [ - ] hh:mm where hh represents the hour (from 0 to 23) and mm represents the minute (from 0 to 59). This is useful for making minor corrections for geographic locations which do not have their own entries in the harmonics database but must rely on data from a well known nearby location.
  -iconstyle N
This option changes the way the  -tooltray icon is displayed.  If N is 0 the icon shows a horizontal line at the approximate tide level.  When N is 1 an arrow is drawn in the direction of movement at the same level.
  -incremental [minutes]
This option puts incremental tide levels to the text window.  The starting date can be specified by -gstart, the interval time is the [minutes] option which defaults to 60, and the duration is controlled by the -numdays option.  It can be used with the -textfile switch to allow unattended batch processing.  The -csv switch can be used to change the incremental tides output to a form suitable for a spreadsheet.
  -indexfile "filename"
Name of index file.
  -keepindex
User select of this option has been disabled. Keepindex is intially off when the program starts, then is enabled the first time a station is manually selected.  Keeps station index in memory (faster, locate), otherwise dumps arrays when done
  -list [N]
This switch produces a listing of all stations in the index file.  If N is 1 or missing, the Longitude/Latitude format is Degrees, Minutes and decimal minutes (123 34.56'W).  If N is 2, the format is decimal degrees (123.5760W).
  -lloff offset and/or *multiplier
This option adjusts the low tide water level by the indicated offset (in feet) and/or multiplier which must be specified as real number(s). This is useful for making minor corrections for geographic locations which do not have their own entries in the harmonics database but must rely on data from a well known nearby location. When both offset and multiplier are specified, they may appear in any order.
  -location "name"
This option overrides the built-in default geographical location and specifies that tidal information is to be generated for the specified name. Matching is case-insensitive and name may be abbreviated so long as the specified string will uniquely identify the target location from all others in the harmonics database.  Normally, the "name" parameter is used with a "sloppy" compare which is case insensitive and can be only the first N characters of a location.  If followed by a station type identifier enclosed in parentheses however, then the name searched for must be an exact match for length, case and station type.  For example:
-location "brighton" would match with "Brighton, Australia" or "Brighton" in England.
-location "Brighton (t)" would only match with "Brighton (t)" in England (secondary station).
  -loctz
This option attempts to display all times in the time zone of the selected location.  While Reference stations have full timezone descriptors in the database, secondary stations only have Meridian information (fixed hours east or west of GMT) and no Daylight Savings Time.  Because of this, secondary stations will display as fixed offset from GMT.
  -ltoff time
This option adjusts the low tide time by the indicated time which must be specified in the format [ - ] hh:mm where hh represents the hour (from 0 to 23) and mm represents the minute (from 0 to 59). This is useful for making minor corrections for geographic locations which do not have their own entries in the harmonics database but must rely on data from a well known nearby location.
  -mapcues [N]
This switch controls the station name pop-up on the Station Map as the mouse moves over the point.  If your computer runs too slow with this option, it can be disabled using -mapcues 0 (Off) on the command line. For -mapcues 1 (Hover) the default, the standard mouse hover times are used.  For -mapcues 2 (Blazingly fast) stations pop up instantaneously but you may experience annoying flickering of the title bar.
  -mapgrid
When set, this switch enables the display of grid lines on the Station Map when WVS map files are used.  There is no control of this switch from the program menus and it is enabled by default.
  -mapmpy
This switch is used to control the initial zoom myltiplier for the station map.  Values range from 0 (entire world) to 4 (x16 zoom).  This switch is saved and set automatically.
  -mark level N.N (Unique)
This option draws a horizontal reference line at (or near) the indicated water level which is specified as a real number, and writes at the bottom of the graph the times at which the mark level is crossed. When used in conjunction with -text, a rising/falling entry will be generated in the table each time the water reaches the indicated level.
  -maxmru N
This option sets the maximum number of Most Recently Used (MRU) entries shown on the File menu. The value can be 0-9 where 0 turns off display of recent stations.
  -middle (Unique)
This option draws a horizontal reference line at (or near) the mean tide level.
  -mllw (Unique)
This option draws a horizontal reference line at (or near) the mean lower low water level.
  -moon (Unique)
Show moon phases on graphs.
  -nearest Longitude Latitude
This option will start the program with the station closest to the given latitude and longitude.  A notification message will be given if no stations are found within 10 miles.  The Latitude and Longitude values are in D.MMn format where D is degrees and MMm is minutes and decimal (tenths) minutes.  Longitude is positive East, negative West. Latitude is positive North, negative South.  For example, to specify a point at 122° 23.4' West, 38° 57.8' North, you would enter the Lon: field to -122.234 and the Lat: field to 38.578.
  -nofill (Unique)
Line graph instead of filled-in graph.
  -nolines (Unique)
This option suppresses the display of tic marks and grid lines.
  -now (Unique)
In clock mode, causes the current time to be displayed in the window. This is handy when the tide clock is set to a different time zone and you want to know what time it is at that location. In graph mode, causes the current time to be indicated on the graph with a cross, and the graph to be centred around the current time if not overridden by -gstart.
  -nowarn
Suppresses big ugly warning message.  This switch is automatically set the first time the configuration file is written.  It is also used to disable the re-direction message box when the -textfile switch is used.
  -numdays N
This switch controls the duration in days of text tide and incremental tide output.
  -nummonths N
This switch sets the number of months output by for text tide calendars.
  -onedate (Unique)
This declutter option will cause graph mode tide time labels to only show the date once per day.
  -onesc N
This switch defines the operation of the ESCape key.  Possible values are 0: do nothing; 1: minimize display window; 2: exit program.
  -onlyone
This switch will only allow a single instance of the program to run.
  -onlytcd
This switch will limit the stations available for selection on the Station Locator window to only those in a binary TCD file or user stations based on those TCD stations.  For more information on TCD files, see the Files section.
  -overview
The Overview mode is a variation of the Graph mode with individual options to present a compressed view of the tides over a longer time.  This option generates a graphical representation of the tidal flow for a two day period (which may be adjusted using -gstretch.) Use -graph in conjunction with -text to generate an ASCII text version of the graph.
  -ps
Generate PostScript™ output
  -raw YYYY:MM:DD:HH:MM [HH:MM]
Raw output from gstart to this time, with optional step (default 1:00)
  -scrollbar (Unique)
In graph mode, shows a scrollbar to be used to scroll the tide prediction time back and forth.
  -showlevels (Unique)
Show tide levels or current speeds on graphs and clocks.
  -skinny (Unique)
This option allows the output to be narrower by abbreviating all time stamps to four-digit military time. For example, 7:28 PM EDT becomes simply 1928.
  -stagger (Unique)
This declutter option will cause graph mode high and low tide time labels alternate, high tide labels will show above low tides. If not set, tide descriptions all appear on the same line.
  -staggerfloat (Unique)
If -stagger is set, this declutter option will cause graph mode high and low tide time labels to float on the tide graph. High tide times show just above the high tide graph point and low tide times show just below the lowest graph point.
  -stats YYYY:MM:DD:HH:MM
Find statistics from gstart to this time
  -subproc N
This switch specifies the algorithm used to apply time and height adjustments for secondary station processing.  This value is initially set to 1 for slower but more accurate processing.
N=0: (Fast) Legacy processing - offsets are NOT accurately applied;
N=1: (NOAA) The default - slower, more extensive processing that closely approximates NOAA tide predictions;
N=2: Same as NOAA but with alternate height multiplier processing.  The standard NOAA corrections apply the multiplier to the gross tide after DATUM is added.  This causes large excursions where the reference station has significant DATUM values.  Other documentation shows that multipliers should only be applied to the tide excursion, then DATUM added after the multiply.
-subproc 1 processing: Secondary height = ((DATUM + Reference height) * secondary height multiplier) + secondary height offset.
-subproc 2 processing: Secondary height = DATUM + (Reference height * secondary height multiplier) + secondary height offset.
  -sunmoon
This option causes the times of sunrise, sunset, moonrise and moonset to be shown in daily tides (text) output.
  -test
This debugging option is useful in clock mode only. It exercises the tidal clock display.
  -text N
This option causes a daily tides listing.  The optional integer argument N specifies the number of days of tide outputs to be produced and defaults to 5 if not specified.  It can be used with the -textfile switch to allow unattended batch processing.  The -csv switch can be used to change the text tides output to a form suitable for a spreadsheet.
  -textascii N
This switch produces a horizontal ASCII character tide graph; the -banner switch makes a vertical ASCII character tide graph. The optional integer argument N specifies the number of days of tide outputs to be produced and defaults to 5 if not specified.  It can be used with the -textfile switch to allow unattended batch processing.
  -textfile "filename"
Causes all output to the text window (daily tides, calendar, etc.) to be re-directed to a disc file.  When WXTide32 is invoked with this switch, a message box will pop up showing the re-direction and file name.  That message box can be disabled by using the -nowarn switch.
  -thin (Unique)
This option leaves out year and time zone from all time stamps.
  -tinc N (Unique)
This option causes hourly labels to be added to the horizontal axis of the graph at specified intervals (default 1 hour).  For the Realtime tide clock, implies -calib.
  -tooltray N
This switch defines to the program when to display an animated tide icon in the tooltray.  Possible values are 0: never show tooltray icon; 1: only when program is minimized; 2: always show icon in tooltray.  When the program is minimized to an icon in the tooltray, a single left click on that icon will restore the program.  The style of the tooltray icon can be changed with the -iconstyle switch.
  -toplines (Unique)
For graph mode when -depthlines is set, this option controls if the depth lines are drawn on top (in front) or behind the tide graph.
  -tz time|tzname
This option may be used to specify a fixed timezone offset. The time value must be specified in the format [ - ] [ + ] hh.mm ,where hh represents the hour (from 0 to 23) and mm represents the minutes (from 0 to 59). For example: -tz 14:00.  Positive values are east of GMT, negative is west.

As an option to a fixed time entry, the name of a timezone can be used instead.  That timezone name must be one of the ones the program knows of.  For example, to set the display timezone to U.S. Eastern Standard Time, the command -tz America/New_York might be used. For further information, please see the Timezone section.
  -units ft|m
Convert units shown to feet "-units ft" or meters "-units m" where applicable
  -userfile "filename"
Name of user (custom) station file.
  -utc
This option causes all times to be displayed in Coordinated Universal Time (UTC).
  -uutc
User's times (gstart, etc.) are in UTC.
  -version
Print WXTide32's version string and exit.
  -weekday (Unique)
Show 3-character abbreviation day of week in dates

## Files

 Optional World Vector Shoreline (WVS) map files
The program can use World Vector Shoreline (WVS) map data in place of the map picture included in the program.  This map is displayed from the Station Locator window when the Map option is checked.  WVS data is public domain high detail gridded vector representation of the coastal shorelines of the world.

While support for the WVS files is in the program, the WVS map files themselves are not. Note that the WVS files used with this and the XTide program are the same as those distributed on the National Geophysical Data Center (NGDC) Global Relief Data CD-ROM.

As of July 2006, sources of WVS map files compatible with WXTide32 were:
http://www.ngdc.noaa.gov/mgg/global/relief/ETOPO5/BOUNDARY/WVS/ - Official NOAA source for ETOPO5 (5-minute gridded) data
 http://harmonics.unh.edu/xtide/files.html - Bob Kennedy's XTide file support site
 http://www.flaterco.com/xtide/files.html - The official XTide site

To install the files just unzip them into the WXTide32 program folder; they will be automatically detected when the program is next started.  Not all files are absolutely needed; the program will find the best available match for any given zoom factor.  The file wvs43.dat is essential for speed when drawing the entire world.  Other files give increasing detail and allow higher zoom factors.  We found that using only wvs43.dat and wvs250k.dat gives great coverage with no speed impact.

The full set of WVS map data consists of the following files:
wvsfull.dat - full resolution - 25,313,280 bytes
wvs250k.dat - 1:250,000       - 18,232,320 bytes
wvs1.dat    - 1:1,000,000     -  4,896,768 bytes
wvs3.dat    - 1:3,000,000     -  5,121,024 bytes
wvs12.dat   - 1:12,000,000    -  2,933,760 bytes
wvs43.dat   - 1:43,000,000    -  2,233,344 bytes

  Ship's Bells sound files (optional)
The program has the ability to play Ship's bells on the half-hour.  The general population may not be interested in this option, but for us sailors, it is comforting to hear the bells while far away from the sea.  Ship's bells count the number of hours and half hours on a 4-hour watch cycle.  The cycle starts with one bell at 12:30 (or 4:30, or 8:30), followed by 2 bells at 1:00, 3 bells at 1:30 and so on until 8 bells at 4:00.  Then the cycle repeats for the 4:30 to 8:00 watch, then finally 8:30 to 12:00.

A mechanism has been built into the program to play the correct bells file at half-hour intervals.  The program looks for files in the program folder named 1bells.wav, 2bells.wav through 8bells.wav.  The name gives the number of bells in that sound file.  These files are not included with the program but can be generated or may be downloaded from the http://wxtide32.com web site download page.  I used Audacity, a freeware sound mixer program, to generate the files from the shipsbell.wav file easily found on the internet.  Unzip or copy the 8 WAV files into the WXTide32 program folder and the next time the program is started the files will be found and the main File menu will have a new entry named Play ship bells.  This menu item will initially be checked (enabled) when the program starts, allowing playing the sound files.  If you have the sound files in the program folder but want to turn them off, uncheck that menu item.  The last state of Play ship bells is not saved when the program exits.

 Harmonics file
A Harmonic file contains the harmonic constant data for various locations throughout the world.  There must be at least one or more harmonic files present with the program. WXTide32 expects this file to be called harmonic subject, of course, to the use of the HFILE environment variable and the -hfile option on the command line or in a config file or as specified in a harmonic index file.
 Binary TCD Harmonics file
WXTide32 has the ability to read binary TCD format tide files. These files are smaller and faster than previous ASCII text files.  Originally written by Jan Depner to support requirements of the U.S. Naval Oceanographic Office (NAVO), the library API and files are now maintained by Dave Flater.  The file libtcd.html (enclosed) describes the file layout and API information.

Limitations of the WXTide32 implementation of libtcd and TCD files:
1) There is no support for updating or writing to the database.
2) Newer TCD files span years 1700-2099 but WXTide32 limits span to 1970-2038.
3) Slack Current time offsets are ignored; capability will be added later.
4) No support for displaying restriction, comments or notes fields.
5) If present for the selected station, the Legalese text shows in the Text Tides window.
 Harmonic index file
The harmonic index file is used by WXTide32 to provide additional information about stations that are present in the harmonic file and provides all information about secondary stations.  It is produced by the Tide2Idx program.  While WXTide32 can be run without an index file, operation will be severely limited.
 User station file
The User Station Manager maintains a file with user defined secondary stations.  By default, the file is named userfile.idx.
 Configuration files
WXTide32 will attempt to read config files in the following order: any and all config files specified with the -config switch; the system config file. Only one config file will be read, except if the -config switch is used multiple times. Config files take effect before the command line is processed except for those specified with -config, which take effect at the place that -config occurs in the command line. The format of a config file is just like the command line, except that you can't do anything fancy.

Arguments can be delimited with double quotes, and # causes the remainder of the line to be ignored.

#Here is an example config file
-loctz -location "Wherever I May Roam"
-fgrise uglybrown  # Ugly brown is actually quite pretty

Note: starting with WXTide32 version 1.2, configuration files can be saved directly.
 Source files
All source code for the program and support utilities is included in the distribution and released under GNU General Public License (enclosed).  You are allowed to change the code and program any way you like so long as it is for non-commercial purposes and you leave appropriate credit for the original authors.  This software is copyrighted and you are NOT allowed to use the program, or any part of it, in a commercial product.  A commercial product is any use for which compensation is received.  You are only allowed to charge nominal distribution fees such as a charge for generating a CDROM.

All files used to build the program are included in the wxtide##.7z file, where ## is the version number.  The files are compressed in the 7-zip format to save space.  Many unzip programs now support 7-zip but the one I use is the free open source program available from http://www.7-zip.org .

The source files are in 4 groups:
Tide2idx.c, tide2idx.ctl and tide2idx.bat make up the indexer module.
Wxtide32.hpj and wxtide32.rtf make up this help system project and source text file.
Libtcd.html documents the TCD interface package.
All the rest of the files make up the wxtide32 program itself.

The program is written in standard ANSII C and compiles correctly with the freeware LCC-win32 compiler and IDE system written by Jacob Navia.  This is my C development system of choice, a thoroughly excellent package with a good user interface, lots of utilities and a great debugger.  As of this date, the LCC-win32 system can be downloaded from http://www.cs.virginia.edu/~lcc-win32/

## Uninstalling WXTide32

This program does not change any data outside of the home directory so uninstall simply consists of deleting the directory into which it was placed.  This directory is generally "C:\Program Files\WXTide32".  To uninstall, simply find this directory using explorer and erase all the files.

If you used the self-installing version, then go to Control Panel -> Add/Remove Programs then click on WXTide32 then Add/Remove to remove the program and Start Menu icons.

## Timezone processing

This program uses timezone data found at http://www.twinsun.com/tz/tz-link.htm.  While there is no official worldwide database of timezones, the one maintained at that site seems to be the most complete and up to date.  If you need to modify timezone rules because of inaccuracies or changes, see the PATCHTZ section.

The following US timezones must be updated to reflect the longer DST starting March 2007:
America/Anchorage
America/Boise
America/Chicago
America/Denver
America/Detroit
America/Juneau
America/Kentucky/Monticello
America/Los_Angeles
America/Louisville
America/Menominee
America/New_York
America/Nome

In case the author has gone cruising, the changes needed to those timezones will look like this:
Old: PATCHTZ America/New_York EST5EDT,M3.2.0/2:00,M11.1.0/2:00
New: PATCHTZ America/New_York EST5EDT,M4.1.0/2:00,M10.5.0/2:00

The timezone data has been compiled from the tzdata2002c data set using a WXTide32 specific timezone rule compiler. The output of that compiler is a series of text data lines describing the timezones in the database, one timezone per line. The first entry of the line is the name of the timezone, usually in the form continent/major_city.  The second entry is the rule under which that timezone is processed into standard and daylight savings time.  An example line from the timezone header file tzdata.h is:

{"America/New_York", "EST5EDT,M4.1.0/2:00,M10.5.0/2:00"}
This timezone is for the Eastern U.S. as shown by the America/New_York entry. The second part of that line is the timezone processing rule which is described as follows (blanks are added for clarity):

std offset dst offset , rule

The expanded format is as follows:

stdoffset[dst[offset][,start[/time],end[/time]]]

std, dst
three or more letters that are the designation for the standard (std) or summer (dst) time zone.  Only std is required.  If dst is omitted, then summer time does not apply in this locale.  Upper- and lowercase letters are allowed.  Any characters except for a leading colon (:), digits, comma (,), minus (-), plus (+), and ASCII NUL (\0) are allowed.

offset
indicates the value one must add to the local time to arrive at Coordinated Universal Time (UTC).  The offset has the form:

hh[:mm[:ss]]
The minutes (mm) and seconds (ss) are optional.  The hour (hh) is required and may be a single digit.  The offset following std is required.  If no offset follows dst, summer time is assumed to be one hour ahead of standard time.  One or more digits may be used; the value is always interpreted as a decimal number.  The hour may be between 0 and 24, and the minutes (and seconds) - if present - between 0 and 59.  If preceded by a "-", the time zone will be east of the  Prime Meridian ; otherwise it will be west (which may be indicated by an optional preceding "+").

rule
indicates when to change to and back from summer time.  The rule has the form:

date/time,date/time
where the first date describes when the change from standard to summer time occurs and the second date describes when the change back happens.  Each time field describes when, in current local time, the change to the other time is made.

The format of date may be one of the following:

Jn
The Julian day n (1 <= n <= 365).  Leap days are not counted.  That is, in all years - including leap years - February 28 is day 59 and March 1 is day 60.  It is impossible to explicitly refer to the occasional February 29.

n
The zero-based Julian day (0 <= n <= 365).  Leap years are counted, and it is possible to refer to February 29.

Mm.n.d
The d'th day (0 <= d <= 6) of week n of month m of the year (1 <= n <= 5, 1 <= m <= 12, where week 5 means "the last d day in month m" which may occur in the fourth or fifth week).  Week 1 is the first week in which the d'th day occurs.  Day zero is Sunday.

The time has the same format as offset except that no leading sign ("+" or "-") is allowed.  The default, if time is omitted, is 02:00:00.

Some examples are:

TZ=EST5EDT
Eastern Standard Time is 5 hours earlier than Coordinated Universal Time (UTC).  Standard time and daylight saving time both apply to this locale.  By default, Eastern Daylight Time (EDT) is one hour ahead of standard time (i.e., EDT4).  Since it is not specified, daylight saving time starts on the first Sunday of April at 2:00 A.M.  and ends on the last Sunday of October at 2:00 A.M.

TZ=EST5EDT4,M4.1.0/02:00:00,M10.5.0/02:00:00
This is the full specification for the default when the  TZ variable is not set.  Eastern Standard Time is 5 hours earlier than Coordinated Universal Time (UTC).  Standard time and daylight saving time both apply to this locale.  Eastern Daylight Time (EDT) is one hour ahead of standard time.  Daylight saving time starts on the first (1) Sunday (0) of April (4) at 2:00 A.M.  and ends on the last (5) Sunday (0) of October (10) at 2:00 A.M.

  PATCHTZ line in index file
While every attempt has been made to provide a useful set of worldwide timezone processing rules, things do change over time.  To support changing rules without having to recompile the program, timezone rules can modified by adding one or more PATCHTZ keyword lines to the index file (harmonic.idx) between the XREF and *END* lines.

Only timezones known to the program can have rules modified; timezone names cannot be changed and new timezone names cannot be added.  However, two empty timezones, named Usertz1 and Usertz2, have been included in the timezone list and can be used to implement new unique timezones.

PATCHTZ lines consist of the PATCHTZ keyword followed by the case-sensitive name of the timezone to change followed by the new rule for that timezone.  Sample lines might look like:

PATCHTZ America/New_York EST5EDT,M3.2.0/2:00,M11.1.0/2:00
PATCHTZ Usertz1 WXTS5WXTD4,M4.1.0/2:00,M10.5.0/2:00

The wxtide32 source file tzdata.h contains the master list of timezones and rules.  PATCHTZ entry changes are not active until the program is restarted.

## Revision History

Version 4.7 2007/02/25
Changed: Implemented new U.S. timezones.
Changed: Multiple pop-ups when config file not writable.  Now only 2 show.
Fixed: Tooltray icon showed incorrect time to next tide when using mark level.

Version 4.6 2006/06/30
Fixed: Crash if User Station menu opened before Location menu.
Fixed: Stations with '#' in name would not load after program restart.
Changed: Setup checks if WXTide32 is running before attempting install.
Added: Version info data to executable file.

Version 4.5 2006/03/09
Fixed: Calendar text output aborts if weekday option is set.
Fixed: Moon phase graphics for 1st and 3rd phases are backwards in Southern Hemisphere.
Fixed: If map window left side moved off left of screen, cursor does not center on click.
Fixed: Ships Bells time improperly handled DST.

Version 4.4 2006/02/27
New Date sequence selection on system preferences y-m-d/m-d-y (-datemdy switch).
New Station map dots have different selectable colors for tide and current stations.
New Station map saves last zoom factor and centers on initial station (-mapmpy switch).
Added: PATCHTZ keyword added to index file supports user changes to timezone rules.
Added: Weekday name display option to mode-specific preferences (-weekday switch).
Fixed: Setup program fails to run install script on some systems.
Fixed: Remove user station does not clear offsets and causes extra save.
Fixed: User station action remove could not be unchecked.
Fixed: Graph mode Home key does not always reset display to present time.
Fixed: Index files were left open after use.
Fixed: un-Implemented new U.S. daylight savings time rules - starts in 2007, NOT 2006!
Changed: Graph mode Alt-G selects date picker, Alt-N selects present time.
Changed: Added T/C character to type field of station list (-list) output.
Changed: Faster sequencing when changing full screen window modes.
Changed: Starting multiple instance now restores previous window size.
Changed: Reduced number of timer calls for Station map popups.
Changed: Smarter rounding of Lon/Lat display strings.
Changed: Cleaned up Preferences dialog.
Changed: Text tide header reference stations longer than 80 characters display on 2 lines.
Changed: Reference "Ostrov Toporkova, Kuril Islands, Russia" to "Ostrov Matua, Kurile Islands".
Changed: Reference "Cuxhaven, Germany" to "Cuxhaven, Steubenhöft, Germany".
Changed: Station "Guam" from separate country list to Marianas.
Changed: Removed lots of unused country entries.
Changed: Etc/GMT timezones reversed offset sign to make POSIX compliant and more intuitive.
Changed: Station list (-list) now works without index file.

Version 4.3 2005/12/27
New Preferences menu reorganized into tabbed interface.
Fixed: Subordinate current stations were not indexed correctly.
Fixed: Subordinate stations with "unknown" offsets sometimes caused a crash.
Fixed: Cannot start program under Win95 - replaced TrackMouseEvent with timer.
Fixed: Printer fonts for text window output were not always fixed pitch.
Fixed: Starting program minimized in graph mode caused assert failure.
Fixed: Changing modes while minimized or maximized lost windows parameters.
Added: Change icon style from tooltray icon right click menu.
Added: Help FAQ to the main help menu.
Added: Can play user installed Ship Bells sounds on the 1/2 hour (1bells.wav..8bells.wav)
Changed: Changing modes from icon now restores display window.
Changed: Maximizing one display mode now applies to all display modes.
Changed: Moved UTC time display option from per-mode to global.
Changed: Hairy display mode renamed Realtime mode to be more intuitive
Changed: Menus and hotkeys were reorganized.
Changed: Implemented new U.S. daylight savings time rules.
Fixed: Corrected Dave Flater's name in the help file FAQ.

Version 4.2 2005/07/22
New Read-only support for binary TCD harmonic files using XTide (http://www.flaterco.com/xtide/) libtcd version 2.0.  See the Files section for limitations.
New Support for user installed World Vector Shoreline (WVS) map data. See the Files section for details.
New Station name pop up on mouse hover over point on Station Map (-mapcues switch).
Changed: Constituent file Harmonic replaced with TCD file harmonics-2004-06-14.tcd.
Changed: File Harmonic.msc renamed Harm_msc to avoid "Insert Disk" installer problems.
Added: Exclude non-TCD files option on Station Selection Menu (-onlytcd switch)
Added: Switch to control grid drawing if using WVS map files on Station Map (-mapgrid switch)
Added: Command line ability to turn off most true/false switches (-someswitch 0).
Added: F1 help key functionality to the station map.
Changed: Titles of the Station Locator and Station Map windows.
Changed: Station list region selections have been consolidated
Changed: The -list switch now lists all stations in the index file either in D.dd or D MMmm format.
Changed: The -listtz switch has been removed.
Changed: Increased resolution of Lon/Lat display and entry to 4 decimal digits.
Changed: Turn off Sort Nearest when cancelling out of Station Locator window.
Changed: Default configuration file settings to fit KISS principle.
Changed: Using freeware http://www.7-zip.org program to compress the files saved 120k bytes.

Version 4.1 2005/06/17
Note about version 4.1:  Secondary station processing has undergone a rewrite so that level multipliers and level offsets are more accurately applied.  While the new algorithm is more robust, it is slightly slower than the original.  To revert to the older method, start the program just once with the switch -subproc 0 on the command line, then save the configuration.
New Export graphics window to a BMP file (-bmp switch).
New ESCape key action can be defined to exit or minimize (-onesc switch).
New Animated tooltray icon shows current state of tide (-tooltray and -iconstyle switches).
New -csv switch to generate spreadsheet output for -text, and -incremental switches.
New Secondary station algorithm to better apply corrections (-subproc switch).
Fixed: Program occasionally exits on error with no error message.
Fixed: -config command line switch does not read specified config file.
Fixed: Hydraulic currents display improperly after mode change.
Fixed: Command line switches do not attach to correct display mode.
Fixed: When program is closed while minimized or maximized, garbage dimensions are saved.
Fixed: Crash when no userfile and program path not same as data file path.
Fixed: Fails to write a default config file if none found on startup.
Fixed: Crash when window height changed to 0 and not minimized.
Fixed: Program aborts with secondary station after numerous mode changes.
Fixed: Calendar Historical amplitude is computed incorrectly for secondary stations.
Fixed: New moon icon has extra black pixels on right border.
Added: Popup Info box before exit if text output commanded and not redirected.
Added: Secondary station text output shows reference station and offsets.
Added: -textascii switch to remove confusion with -graph and -text.
Added: Error message if Date Picker common control does not start (comctl32.dll older than 4.70).
Added: Clock and hairy modes now update synchronized to system minute change.
Added: Option to only allow one instance of the program (-onlyone switch).
Changed: Made -text, -textascii, -calen, and -incremental mutually exclusive.
Changed: Help description did not match program use of -incremental switch.
Changed: Help file command line switch descriptions reorganized.
Changed: -help switch list rewritten to include new, and remove obsolete switches.
Changed: Removed -geometry and -ppm command line switches.
Changed: Removed "Graph" from window title when starting in graph mode.
Changed: Calendar header text Historical to Predicted historical.
Changed: Text tide value resolution changed from hundredths to tenths.
Changed: Moved main menu Load Config... and Save As... to new Legacy config submenu.
Changed: The -autosave switch is now immediate and not delayed until exit.

Version 4.0 2004/01/30
Fixed: Crash when selecting invalid numbered recent station entry.
Fixed: Hang when starting program with no wxtide32.cfg file.
Fixed: Data files only useable when in program folder.
Fixed: Crash when starting program with no harmonic.idx file.
Fixed: Crash with no error message when internal failure occurs.
New User Station Manager supports an unlimited number of user entered secondary tide and current stations.  All station data are supported including sort region, position and timezone.
Added: Station index types 'U' and 'u' for user tide and current stations.
Added: Optional secondary station line field for timezone name.
Changed: Location dialog to support display select of user stations.
Fixed: Moon phase white face displayed backwards.
Changed: -tz command line option offset now limited to less than 24 hours.
Updated Harmonic to 2004/01/01 XTide (http://www.flaterco.com/xtide/) data file with 44 new reference stations for England, Ireland and Scotland.
Fixed: The last reference station of a harmonic file would not load.
New -nearest command line option starts with the nearest station to a given Longitude and Latitude..
Added: Email support to Help menu.
Lots of clean up and small bug fixes.

Version 3.1 2003/01/20
Corrected a bug that would cause a crash when starting text tides when a specific set of circumstances occurred. Oops. Sorry folks!
Changed help file FAQ and rewrote main graphic mode descriptions.

Version 3.0 2003/01/12
Note: The configuration layout has changed. Existing configuration files will update automatically when saved the first time.
New individually saved options for each mode including what is shown, how it is shown, and the window size and position.
New Overview mode (a decluttered and squeezed graph mode) gives visual tide overview; a 1000 pixel wide window shows 2 weeks of tides (-overview).
New graph mode display declutter options:
Alternate high/low tide times (-stagger),
Float alternate tide times on tide line (-staggerfloat),
Show 1 date per day (-onedate).
New option to hide graph mode depth lines, or show behind (-depthlines), or on top (-toplines) of graph.
New option to disable all depth and time marks (-nolines).
Preferences menu has been reorganized and condensed.
Colors menu has been condensed.
Corrected error toggling between fixed and local timezones.
New keyboard accelerators that use single keys same as File menu.
Corrected a really insidious problem with long custom station names.
Corrected a problem changing from secondary to reference station.
Corrected Clock mode showing wrong background color.
Changed Calendar header.
Changed window position validate logic to work better.
Changed config file write of file names relative to program folder.
New Text Tide Options menu separate from graphics preferences.
New multiple months for calendar output (-nummonths).
New calendar Date Picker control for text tides and graph mode start.
Added keyboard Alt-G and Alt-N to select Date Picker from graph mode.
New Caption display with station name option (-caption).
Changed main graphic window text logic to account for font size.
Increased text tide output buffer size to 65,000 bytes.
Added Cancel option to exit save message.
Added center on crosshair time when switching from overview to graph with crosshair active.

Version 2.9 2002/11/20
Corrected two timezone rule processing errors that caused some single timezone (no DST) and absolute day of year (J type) timezones to show incorrect converted times.
Recorrected the version 2.7 correction that removed duplicate subreg.40 from index.
Fixed timezone offsets now display as timezone name: UTC+n.

Version 2.8 2002/10/10
Updated Harmonic to 2002/09/12 XTide (http://www.flaterco.com/xtide/) data file.
Corrected index reference station assignments for Acapulco, Adelade and Gibraltar. This should restore the Mediterranean stations that were lost in version 2.7.
New Timezone rule parser and handlers to support remote timezones.
Timezone change rules are no longer limited to US change times.
Converted tzdata2002c from (http://www.twinsun.com/tz/tz-link.htm).
New option to display tides in any timezone the program knows of with extensive changes to Preferences and Custom Station menus to support that function.
New Secondary stations now display in their meridian UTC timezone when using Remote Station timezone (-loctz) option.
New Most Recently Used (MRU) history with Added -maxmru command line switch.
New Crosshair display.
Left and Right Arrow keys display and move the crosshair -incremental in time (default 1 hour).
Ctl-Left/Right moves 1 tide.
Crosshair hides with Esc.
In Graph mode, display scrolls to keep crosshair in view.
New Home key now centers Graph mode display to current time (Now).
Changed station information "timezone" to "Meridian" which is more accurate.
Updated my email address in the readme and help files.
Changed main menu name "Options" to "File".
Changed main menu item "Colors..." to "Colors & Fonts...".
Fixed the correction to put the station name on text outputs.
Changed calendar output to include year and the month's highest/lowest values in header.
Corrected custom station level offset errors across config save and load.
Removed user access to the -keepindex option and made it's operation automatic.

Version 2.7 2002/02/20
Added "Visit WXTide32.com" to help menu.
Modified About box to include WXTide32.com base web site.
Added -append command line switch to include "- WXTide32" in window name.
Corrected some variables that were miss-cast and gave LCC compiler warnings.
Corrected initial graphic window size validation to include full screen.
Because of UKHO copyright notice, tidal data will no longer be provided for England, Ireland or Scotland.
Updated Harmonic to 2001/09/21 XTide (http://www.flaterco.com/xtide/) data replacing Admiralty, Japan and Alaska sets.
Added Harmonic.msc with 91 additional stations with (I believe) historically clear copyright pedigrees.
Corrections to Tide2idx station index builder and control file.
Found that Tide24 subreg.40 and 42 are identical so deleted subreg.40 from index.
Added FAQ section to help file.
Corrected a secondary to reference station bug in Loclib.c.
Removed code for Java since web applet is no longer available.

Version 2.6 2000/01/20
Fixed tiny graphics page printing under Windows 95! Finally!!
Added Japanese harmonics data set with 716 reference stations from XTide site to index file.
Added active links to help file.

Version 2.5 1999/09/16
Corrected a bug in calendar output that caused missing final tides for all days of some weeks.
Corrected wrong moon phase occasionally showing in text tide output.
Corrected "Missing Year" error with HARMONIC.CAN data set.
Change to skip interactive station selection if -textfile and -nowarn are set.
Changed help file format to use a Word 97 help assistant.
Changed program icon to remove unneeded image versions.
Submitted program to http://www.simtel.net/simtel.net/ to make downloading easier world-wide.

Version 2.4 1998/09/10
Corrected hairy mode occasionally showing previous, not next tides.
Added incremental text tide output with increment in minutes specified on Preferences menu. Uses "Number of Days" (on Preferences menu) for duration.
Added "-incremental [minutes]" command line switch for above.
Full program ZIP file now has a small Setup.exe for auto-install.
Changed default WXTide32.cfg file to set better default options.
Corrected Astronomical data pop-up always using left justify and added border to box.
Corrected graph mode time jump with -now and time scroll bar.
Added auto time increments based on stretch factor.
Height units are now removed when -skinny is active.
Added minimize and maximize controls to Text Tide window.
Added font selection to Color Menu for main and text window fonts.
Added "Loading station index..." busy box.
Added Location menu logic so that when a Region, Country, or State is selected, incompatible entries in the other 2 will disable.
Corrected many time zones not showing correct DST when using -loctz switch (I hope).
Changed Print graph to maintain graph window aspect ratio and added a title line with the date printed and the station name.
Changed Text tides window to disable text wrap and added horizontal scroll bar.

Version 2.3 1998/08/12
Corrected location map not centering on clicked point.
Changed -location switch parameter to allow optional type code for exact match.
Location map on/off is now saved in configuration file.
New "-textfile filename" command line switch to redirect text window contents to disk file.  Include the -nowarn command line switch to inhibit the message box.
Moved Quebec (Canada) harmonic data set to top of index file since a knowledgeable source reports that data is much more accurate.
Changed Tide2idx.exe to omit secondary stations on the St. Lawrence River for same reason as above.
Changed Lele Harbor, Kusale Isl, from Carolina Islands to Micronesia (F.S.M.).
Added Canadian harmonics data set from XTide site to index file. Still unsorted for Region:State and all 1014 stations default to Canada for now.  I'll be working on parsing these stations into the correct areas for a future release.
Changed tide calendar format to fit on one page and enhance readability and added moon phase change codes at the dates they occur.

Version 2.2 1998/06/20
Corrected -gstretch option save.
Converted source to compile using the freeware LCC compiler system. You can pick up a free copy at: http://www.cs.virginia.edu/~lcc-win32/
Lots of minor clean-up to source.
Updated Harmonic data file to 1998/06/01 from the XTide site.
Updated Quebec harmonic data set to 1998/05/18 version.
Corrected change in moon phase not showing on first day of daily tides.
Added Scroll Bar time set to Graph mode! Scroll time by 1 Hour, 1 Screen, or drag the thumb to any date in the data base.
Added option on Preferences menu to enable Scroll Bar time.
Changed Graph mode display to use rising/falling tide colors like Hairy mode.
Added option on Preferences menu to enable remote timezone display since the LCC compiler handles timezones much better.

Version 2.1 1998/03/27
Added moonrise/set times to pop-up menu and (optional) Daily Tides.
Added "Show sun/moon data in Daily Tides" option to Preferences menu.
Renamed "List Tides" to "Daily Tides".
Corrected auto-conversions not always changing before restart.
Corrected conversion of level offsets from feet to meters not being applied when reference station data was in meters.
Corrected an extra tide being appended to last day on Daily Tides.
Put "Print Graph" back in due to popular demand.
Corrected "Print Graph" double image problem.
More corrections to mark level processing for secondary stations.
Added mark crossing time ticks to Hairy mode display.
Enhanced Drag-and-Drop file name expansion.
Added the Revision history to help file.

Version 2.0 1998/03/18
NOTE: The Index file format for secondary stations has been changed to support the definition of both level multipliers and offsets for the same tide. Version 2.0 will not work with index files from previous versions unless you are only using reference stations.
Corrected tide prediction mark processing for secondary stations.  This should clean up slack water and mark crossings not always showing the correct time when unequal offsets are in effect.
Cleaned up hairy display of currents so background paints correctly.
Removed List Switches menu item since they are now in on-line help.
Added line graphs switch (-nofill) to Preferences menu.
Added conversion of special characters that are used in some German station names.
Corrected manual entry of Lat/Lon on the Location menu.
Corrected Tide2Idx converting wrong substation Lat/Lon occasionally.
Corrected and added several index reference station assignments.
Added auto-correction of many bad secondary timezones and Lat/Lon. A new section has been added to Tide2Idx.CTL to handle all the typos I've found in the secondary station data.
Many changes to Tide2Idx. Region/Country/State parsing is now much better but still has a ways to go.
Updated help file.
Separated level multipliers and offsets so BOTH can now be defined. This was a biggie and needed changes to the tidal prediction engine and Tide2Idx.
Added an alternate form to -hloff and -lloff tide level switches:
-lloff [*|x]multiplier [-]offset (either or both, in any order)
Index now includes 361 new secondary stations with both level multipliers and offsets that previously could not be used.
The index file has been streamlined with extraneous zeros (and sometimes, decimal points) removed so that the file is smaller and loads faster.
Where secondary stations have unknown offsets, the program now tries to use the opposite tide value (if valid) rather than setting the unknown to 0.

Version 1.3 1998/03/10
Added online-help! (I hope it was worth all that typing)
Added Quebec harmonic data set of 39 stations on the St-Lawrence river using use 69 constituents.
Made Save menu option grey out when no changes have been made.
Corrected Print Text Tides menu entry occasionally not un-graying.
Cleaned up message boxes.
Location menu now remembers if map was active last time location menu was active.
Full self extracting version of the program (available from "http://www.shipsstore.com") now auto-installs and makes a WXTide32 start folder.  In case of trouble, you can still unzip manually using WinZip or PKUNZIP.

Version 1.21 1998/02/26
Corrected sun rise/set picking up wrong day occasionally.
Corrected "changed parameters" detection so that prompt to save parameters is smarter.
Corrected custom station offsets not saving when high and low offsets (time or level or multiplier) were identical.
Removed "Save windows with configuration" switch since that was only for testing and was not supposed to be in the released version.
Revamped Prefrences menu (again) to fit on 640x480 displays.
Added ability to have config file as first command line parameter with extra switches.  Previously, if a config file name was passed as the first parameter, then no additional switches could be specified.
Added -numdays switch (Preferences menu).
Split program zip file on the download page into program and source files to reduce file size.

Version 1.2 1998/02/20
Automatic conversion of knots^2 to knots (enabled by a new switch on the flags menu).  This is for those of you who wanted more human readable outputs for those stations with hydraulic currents.
Configuration save and load! Saves all program switches and optionally, the size and position of the main, text, and location map windows. You can use long descriptive names with embedded spaces for all configuration file names.
Custom station entry by menu.  Lets you set up all the data for your local station (as long as you know the offsets from a given reference station). No more cryptic switches to set up custom stations.
Drag-and-Drop.  Just drag a *.wxt or *.cfg file onto a WXTide32 icon and it will start with the options configured in that file.
Print Text Tides window data directly from the main menu.
Cleaned up more focus problems.
Renamed and reorganized the Preferences menu.
Auto-save changed settings option will save all settings and options to the current configuration file on program exit.
Save window positions and sizes when saving configuration option.
Options to convert units to feet or meters.
The -gstretch option can now be changed interactively.
Moon phase can now be shown on graphics screens.
Disabled OFFSETSTEXTONLY abort.
More friendly auto-start of Location select menu if WXTide32 is started with an invalid station name.
Separated Background color into Day and Night backgrounds to give a more visual indication of day boundaries.
Slight format changes to text tides and calendar output.
Added a pop-up information block when a mouse button is clicked inside the main graphics screen showing tidal and astronomical data at the time under the mouse pointer.
Corrected "Start date.." option to begin at midnight on date selected.

Version 1.1 1998/02/10
Started using version numbers. I'm making the current version 1.1 just so everybody knows that this isn't the first release.
Fixed "-units" command line switch.
Made "-location" name on command line case insensitive. Also made any trailing (T), (C) or (t) find the nearest match.
Removed "Print" from the main menu since it doesn't work well (yet).
Corrected day-of-week display for secondary stations on text tides output.
Added feet/meters selection with auto conversion to the Flags menu.
Added "List Switches" to main menu for a handy quick reference.
Added "-custname" switch so custom locations can be named.  NOTE: this only has an effect if custom station offsets are active which means you have specified -hloff -htoff -lloff and/or -ltoff (with the appropriate parameters) in the command line.
Added Help->About pulldown menu to make it easier to get the current version info.
Cleaned up several window focus problems.
Changed copyright assignee to my name (oops).
Included newest 1998/02/08 harmonic data file from Dave Flater's XTide site.
Reduced default "-graph" mode width to 640 (was 960).
Corrected error where changing from current station to tidal station did not change to levels from currents.
Fixed Text Tide output so that current stations show slack water in all modes, not just hairy mode.
Added hourglass cursor while loading harmonic data.
Added invalid switch error message (with switch encountered) on start-up.
Changed Tide2idx.ctl to make the Baltimore reference station Baltimore (Fort McHenry), Maryland.

## References

"Manual of Harmonic Analysis and Prediction of Tides" Special Publication No. 98, Revised (1940) Edition. United States Government Printing Office, 1941.
"Computer Applications to Tides in the National Ocean Survey". Supplement to the "Manual of Harmonic Analysis and Prediction of Tides" (Special Publication No. 98). National Ocean Service, National Oceanic and Atmospheric Administration, U.S. Department of Commerce, January 1982.

## Copyright

This software is copyright © 1998 - 2007 by Mike Hopper and is based on Xtide copyright © 1997 by David Flater. The software is free and its usage is covered under the terms of the GNU General Public License as published by the Free Software Foundation; either version 2 of the License, or (at your option) any later version.

This program and the output it produces has NOT been verified by any official authorizing agency so the determination of suitability as to purpose or use is left to the user.  This means that you should not rely solely on the tide predictions from this program but should use any and all available sources before making any decisions.

This software is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details. You should have received a copy of the GNU General Public License along with this program. If not, write to the Free Software Foundation, Inc., 675 Mass Avenue, Cambridge, MA 02139, USA.

## Authors

WXTide32 is maintained by Mike Hopper (support@wxtide32.com) and has a support page at: http://WXTide32.com

The program is based on Xtide version 1.6.2, written by David Flater. The XTide site is: http://www.flaterco.com/xtide/

What follows is the list of contributors from the original WinTide program by Paul Roberts.

Additional contributors to the development of the software include:
Andrew Davidson (andrew.davidson@eng.sun.com), Dale DePriest (daled@cadence.com), Jack Greenbaum (jackg@crc.ricoh.com), Karl Hahn (hahn@lds.loral.com), Alex Jones (alex@slothdom.demon.co.uk), Bob Kenney (rmk@unh.edu), Geoff Kuenning (geoff@ficus.cs.ucla.edu), Rob Miracle (rwm@mpgn.com), Dean Pentcheff (dean@tbone.biol.sc.edu), Jef Poskanzer (jef@ee.lbl.gov), Paul Roberts (paul@slothdom.demon.co.uk), Greg Seidman (anthro@cs.umd.edu), Jeff Small (jeff@cjsa.com), Frank Smith (frank@nwra.com), Tom Varga (tvarga@lsil.com) and Georg Vollmers (georg@egalize.han.de).

This manual page was written by C. Jeffery Small (jeff@cjsa.com). The unprofessional-sounding parts were added later by David Flater. Converted to windows help file by Paul Roberts (paul@slothdom.demon.co.uk).

## GPL

Version 2, June 1991

Copyright © 1989, 1991 Free Software Foundation, Inc.
675 Mass Ave, Cambridge, MA 02139, USA
Everyone is permitted to copy and distribute verbatim copies of this license document, but changing it is not allowed.

Preamble

The licenses for most software are designed to take away your freedom to share and change it. By contrast, the GNU General Public License is intended to guarantee your freedom to share and change free software--to make sure the software is free for all its users. This General Public License applies to most of the Free Software Foundation's software and to any other program whose authors commit to using it. (Some other Free Software Foundation software is covered by the GNU Library General Public License instead.) You can apply it to your programs, too.

When we speak of free software, we are referring to freedom, not price. Our General Public Licenses are designed to make sure that you have the freedom to distribute copies of free software (and charge for this service if you wish), that you receive source code or can get it if you want it, that you can change the software or use pieces of it in new free programs; and that you know you can do these things.

To protect your rights, we need to make restrictions that forbid anyone to deny you these rights or to ask you to surrender the rights. These restrictions translate to certain responsibilities for you if you distribute copies of the software, or if you modify it.

For example, if you distribute copies of such a program, whether gratis or for a fee, you must give the recipients all the rights that you have. You must make sure that they, too, receive or can get the source code. And you must show them these terms so they know their rights.

We protect your rights with two steps: (1) copyright the software, and (2) offer you this license which gives you legal permission to copy, distribute and/or modify the software.

Also, for each author's protection and ours, we want to make certain that everyone understands that there is no warranty for this free software. If the software is modified by someone else and passed on, we want its recipients to know that what they have is not the original, so that any problems introduced by others will not reflect on the original authors' reputations.

Finally, any free program is threatened constantly by software patents. We wish to avoid the danger that redistributors of a free program will individually obtain patent licenses, in effect making the program proprietary. To prevent this, we have made it clear that any patent must be licensed for everyone's free use or not licensed at all.

The precise terms and conditions for copying, distribution and modification follow.

GNU GENERAL PUBLIC LICENSE
TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

0. This License applies to any program or other work which contains a notice placed by the copyright holder saying it may be distributed under the terms of this General Public License. The "Program", below, refers to any such program or work, and a "work based on the Program" means either the Program or any derivative work under copyright law: that is to say, a work containing the Program or a portion of it, either verbatim or with modifications and/or translated into another language. (Hereinafter, translation is included without limitation in the term "modification".) Each licensee is addressed as "you".

Activities other than copying, distribution and modification are not covered by this License; they are outside its scope. The act of running the Program is not restricted, and the output from the Program is covered only if its contents constitute a work based on the Program (independent of having been made by running the Program). Whether that is true depends on what the Program does.

1. You may copy and distribute verbatim copies of the Program's source code as you receive it, in any medium, provided that you conspicuously and appropriately publish on each copy an appropriate copyright notice and disclaimer of warranty; keep intact all the notices that refer to this License and to the absence of any warranty; and give any other recipients of the Program a copy of this License along with the Program. You may charge a fee for the physical act of transferring a copy, and you may at your option offer warranty protection in exchange for a fee.

2. You may modify your copy or copies of the Program or any portion of it, thus forming a work based on the Program, and copy and distribute such modifications or work under the terms of Section 1 above, provided that you also meet all of these conditions:

 a) You must cause the modified files to carry prominent notices stating that you changed the files and the date of any change.

 b) You must cause any work that you distribute or publish, that in whole or in part contains or is derived from the Program or any part thereof, to be licensed as a whole at no charge to all third parties under the terms of this License.

 c) If the modified program normally reads commands interactively when run, you must cause it, when started running for such interactive use in the most ordinary way, to print or display an announcement including an appropriate copyright notice and a notice that there is no warranty (or else, saying that you provide a warranty) and that users may redistribute the program under these conditions, and telling the user how to view a copy of this License. (Exception: if the Program itself is interactive but does not normally print such an announcement, your work based on the Program is not required to print an announcement.)

These requirements apply to the modified work as a whole. If identifiable sections of that work are not derived from the Program, and can be reasonably considered independent and separate works in themselves, then this License, and its terms, do not apply to those sections when you distribute them as separate works. But when you distribute the same sections as part of a whole which is a work based on the Program, the distribution of the whole must be on the terms of this License, whose permissions for other licensees extend to the entire whole, and thus to each and every part regardless of who wrote it. Thus, it is not the intent of this section to claim rights or contest your rights to work written entirely by you; rather, the intent is to exercise the right to control the distribution of derivative or collective works based on the Program. In addition, mere aggregation of another work not based on the Program with the Program (or with a work based on the Program) on a volume of a storage or distribution medium does not bring the other work under the scope of this License.

3. You may copy and distribute the Program (or a work based on it, under Section 2) in object code or executable form under the terms of Sections 1 and 2 above provided that you also do one of the following:

 a) Accompany it with the complete corresponding machine-readable source code, which must be distributed under the terms of Sections 1 and 2 above on a medium customarily used for software interchange; or,

 b) Accompany it with a written offer, valid for at least three years, to give any third party, for a charge no more than your cost of physically performing source distribution, a complete machine-readable copy of the corresponding source code, to be distributed under the terms of Sections 1 and 2 above on a medium customarily used for software interchange; or,

 c) Accompany it with the information you received as to the offer to distribute corresponding source code. (This alternative is allowed only for noncommercial distribution and only if you received the program in object code or executable form with such an offer, in accord with Subsection b above.) The source code for a work means the preferred form of the work for making modifications to it. For an executable work, complete source code means all the source code for all modules it contains, plus any associated interface definition files, plus the scripts used to control compilation and installation of the executable. However, as a special exception, the source code distributed need not include anything that is normally distributed (in either source or binary form) with the major components (compiler, kernel, and so on) of the operating system on which the executable runs, unless that component itself accompanies the executable. If distribution of executable or object code is made by offering access to copy from a designated place, then offering equivalent access to copy the source code from the same place counts as distribution of the source code, even though third parties are not compelled to copy the source along with the object code.

4. You may not copy, modify, sublicense, or distribute the Program except as expressly provided under this License. Any attempt otherwise to copy, modify, sublicense or distribute the Program is void, and will automatically terminate your rights under this License. However, parties who have received copies, or rights, from you under this License will not have their licenses terminated so long as such parties remain in full compliance.

5. You are not required to accept this License, since you have not signed it. However, nothing else grants you permission to modify or distribute the Program or its derivative works. These actions are prohibited by law if you do not accept this License. Therefore, by modifying or distributing the Program (or any work based on the Program), you indicate your acceptance of this License to do so, and all its terms and conditions for copying, distributing or modifying the Program or works based on it.

6. Each time you redistribute the Program (or any work based on the Program), the recipient automatically receives a license from the original licensor to copy, distribute or modify the Program subject to these terms and conditions. You may not impose any further restrictions on the recipients' exercise of the rights granted herein. You are not responsible for enforcing compliance by third parties to this License.

7. If, as a consequence of a court judgement or allegation of patent infringement or for any other reason (not limited to patent issues), conditions are imposed on you (whether by court order, agreement or otherwise) that contradict the conditions of this License, they do not excuse you from the conditions of this License. If you cannot distribute so as to satisfy simultaneously your obligations under this License and any other pertinent obligations, then as a consequence you may not distribute the Program at all. For example, if a patent license would not permit royalty-free redistribution of the Program by all those who receive copies directly or indirectly through you, then the only way you could satisfy both it and this License would be to refrain entirely from distribution of the Program. If any portion of this section is held invalid or unenforceable under any particular circumstance, the balance of the section is intended to apply and the section as a whole is intended to apply in other circumstances. It is not the purpose of this section to induce you to infringe any patents or other property right claims or to contest validity of any such claims; this section has the sole purpose of protecting the integrity of the free software distribution system, which is implemented by public license practices. Many people have made generous contributions to the wide range of software distributed through that system in reliance on consistent application of that system; it is up to the author/donor to decide if he or she is willing to distribute software through any other system and a licensee cannot impose that choice. This section is intended to make thoroughly clear what is believed to be a consequence of the rest of this License.

8. If the distribution and/or use of the Program is restricted in certain countries either by patents or by copyrighted interfaces, the original copyright holder who places the Program under this License may add an explicit geographical distribution limitation excluding those countries, so that distribution is permitted only in or among countries not thus excluded. In such case, this License incorporates the limitation as if written in the body of this License.

9. The Free Software Foundation may publish revised and/or new versions of the General Public License from time to time. Such new versions will be similar in spirit to the present version, but may differ in detail to address new problems or concerns. Each version is given a distinguishing version number. If the Program specifies a version number of this License which applies to it and "any later version", you have the option of following the terms and conditions either of that version or of any later version published by the Free Software Foundation. If the Program does not specify a version number of this License, you may choose any version ever published by the Free Software Foundation.

10. If you wish to incorporate parts of the Program into other free programs whose distribution conditions are different, write to the author to ask for permission. For software which is copyrighted by the Free Software Foundation, write to the Free Software Foundation; we sometimes make exceptions for this. Our decision will be guided by the two goals of preserving the free status of all derivatives of our free software and of promoting the sharing and reuse of software generally.              NO WARRANTY

11. BECAUSE THE PROGRAM IS LICENSED FREE OF CHARGE, THERE IS NO WARRANTY FOR THE PROGRAM, TO THE EXTENT PERMITTED BY APPLICABLE LAW. EXCEPT WHEN OTHERWISE STATED IN WRITING THE COPYRIGHT HOLDERS AND/OR OTHER PARTIES PROVIDE THE PROGRAM "AS IS" WITHOUT WARRANTY OF ANY KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE. THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE OF THE PROGRAM IS WITH YOU. SHOULD THE PROGRAM PROVE DEFECTIVE, YOU ASSUME THE COST OF ALL NECESSARY SERVICING, REPAIR OR CORRECTION.

12. IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN WRITING WILL ANY COPYRIGHT HOLDER, OR ANY OTHER PARTY WHO MAY MODIFY AND/OR REDISTRIBUTE THE PROGRAM AS PERMITTED ABOVE, BE LIABLE TO YOU FOR DAMAGES, INCLUDING ANY GENERAL, SPECIAL, INCIDENTAL OR CONSEQUENTIAL DAMAGES ARISING OUT OF THE USE OR INABILITY TO USE THE PROGRAM (INCLUDING BUT NOT LIMITED TO LOSS OF DATA OR DATA BEING RENDERED INACCURATE OR LOSSES SUSTAINED BY YOU OR THIRD PARTIES OR A FAILURE OF THE PROGRAM TO OPERATE WITH ANY OTHER PROGRAMS), EVEN IF SUCH HOLDER OR OTHER PARTY HAS BEEN ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.          END OF TERMS AND CONDITIONS

Appendix: How to Apply These Terms to Your New Programs

If you develop a new program, and you want it to be of the greatest possible use to the public, the best way to achieve this is to make it free software which everyone can redistribute and change under these terms.

To do so, attach the following notices to the program. It is safest to attach them to the start of each source file to most effectively convey the exclusion of warranty; and each file should have at least the "copyright" line and a pointer to where the full notice is found.

 <one line to give the program's name and a brief idea of what it does.> Copyright (C) 19yy <name of author>

 This program is free software; you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation; either version 2 of the License, or (at your option) any later version.

 This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

 You should have received a copy of the GNU General Public License along with this program; if not, write to the Free Software Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA. Also add information on how to contact you by electronic and paper mail. If the program is interactive, make it output a short notice like this when it starts in an interactive mode:

 Gnomovision version 69, Copyright (C) 19yy name of author Gnomovision comes with ABSOLUTELY NO WARRANTY; for details type `show w'. This is free software, and you are welcome to redistribute it under certain conditions; type `show c' for details. The hypothetical commands `show w' and `show c' should show the appropriate parts of the General Public License. Of course, the commands you use may be called something other than `show w' and `show c'; they could even be mouse-clicks or menu items--whatever suits your program. You should also get your employer (if you work as a programmer) or your school, if any, to sign a "copyright disclaimer" for the program, if necessary. Here is a sample; alter the names:

Yoyodyne, Inc., hereby disclaims all copyright interest in the program `Gnomovision' (which makes passes at compilers) written by James Hacker.

<signature of Ty Coon>, 1 April 1989 Ty Coon, President of Vice This General Public License does not permit incorporating your program into proprietary programs. If your program is a subroutine library, you may consider it more useful to permit linking proprietary applications with the library. If this is what you want to do, use the GNU Library General Public License instead of this License.

## Glossary

* Daytime and Nighttime hours are computed from the local sunrise/sunset times for the station currently selected and is based on the Logitude, Latitude and time zone for that station.

* Datum is the reference point from which tidal values are set.  This is noramlly, but not always 0.

* Mean Lower Low Water is the lowest normally occuring tide level.

* UTC (Universal Coordinated Time) is the universal time standard based on the time at Greenwich, England.

* Hydraulic currents are a form of current that when computed with the standard tidal formulae results in the speed (in knots) squared.
