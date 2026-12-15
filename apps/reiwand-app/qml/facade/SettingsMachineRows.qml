pragma Singleton

import QtQuick
import io.github.reiwand.app

QtObject {
    function screen() {
        return [App.tr("Wallpaper"), App.tr("Remove the wallpaper"), App.tr("General fit"), App.tr("Background color"), App.tr("List in rotation"), App.tr("HDR"), App.tr("Sound of this wallpaper"), App.tr("Volume of this wallpaper"), App.tr("Where the screens are"), App.tr("Filter"), App.tr("Effects left out")].map(text => ({
                    "place": "screen",
                    "text": text
                })).concat([["pause", App.tr("Pause when a full-screen window covers the wallpaper"), App.tr("When you play or watch a film in full screen, the wallpaper stops drawing and uses nothing.")], ["pause", App.tr("Pause on battery")], ["pause", App.tr("Pause with the screen locked")], ["layouts", App.tr("No layout")], ["layouts", App.tr("Save this layout…")]].map(row => Object.assign({
                    "place": row[0],
                    "text": row[1]
                }, row.length > 2 ? {
                    "explain": row[2]
                } : {})));
    }

    function places() {
        return [["carry", App.tr("Export my configuration…")], ["carry", App.tr("Import a configuration…")], ["grants", App.tr("What scenes may use")], ["sound", App.tr("Let scenes play their sounds")], ["sound", App.tr("Let scenes react to the sound that plays")], ["sound", App.tr("Silence wallpapers while another application plays sound")], ["media", App.tr("What plays now")], ["media", App.tr("Fetch covers from the internet")], ["lights", App.tr("Send colors to RGB lighting")], ["lights", App.tr("Connection")], ["lights", App.tr("OpenRGB on another computer")], ["lights", App.tr("OpenRGB server")], ["lights", App.tr("When a covered wallpaper pauses")], ["lights", App.tr("Test every device")], ["advanced", App.tr("Graphics card")], ["advanced", App.tr("Restart the wallpaper service now")], ["advanced", App.tr("HDR, extra bright colors")], ["advanced", App.tr("Depth quality")], ["advanced", App.tr("Repair")], ["advanced", App.tr("Reload settings")], ["advanced", App.tr("Check the library")], ["advanced", App.tr("Licenses")], ["advanced", App.tr("For tests")], ["depth", App.tr("Allow downloading the depth model")], ["depth", App.tr("Smart fill")], ["depth", App.tr("Size and license")], ["depth", App.tr("Saved layers")], ["depth", App.tr("Details")], ["depth", App.tr("Downloaded from")], ["depth", App.tr("Checked with")], ["depth", App.tr("Runs with")], ["version", App.tr("Version")], ["version", App.tr("Install new versions by itself")], ["version", App.tr("Graphics")], ["version", App.tr("Data model")], ["version", App.tr("Configuration")], ["testing", App.tr("Restart the daemon now")], ["testing", App.tr("Surface name")], ["testing", App.tr("Draw with the processor")], ["testing", App.tr("Depth drawn by the processor")]].map(pair => ({
                    "place": pair[0],
                    "text": pair[1]
                }));
    }
}
