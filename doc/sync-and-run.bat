@echo off
chcp 65001 >nul
cls

echo ==============================================
echo  Sync code from Ubuntu...
echo ==============================================

set SRC=\\192.168.1.6\devtools\file-helper
set DEST=C:\workspace\file-helper

robocopy "%SRC%" "%DEST%" /MIR /XD node_modules dist build target .git .idea .vscode /XF *.log *.tmp

echo.
echo ==============================================
echo  Sync done! Starting dev server...
echo ==============================================
echo.

cd /d "%DEST%"

pause