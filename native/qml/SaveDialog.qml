import QtQuick.Dialogs
// Asks where a new file goes. Some desktops, GNOME among them, give back the name exactly as it was
// typed. The ending that is missing is added here, so that nobody has to type it. The controller and
// the engine still check the name, and an existing file is still refused.
FileDialog{
 fileMode:FileDialog.SaveFile
 readonly property url chosenFile:withEnding(selectedFile)
 function withEnding(file){
  const name=file.toString(),ending="."+defaultSuffix,first="."+defaultSuffix.split(".")[0]
  if(name===""||defaultSuffix===""||name.endsWith("/")||name.endsWith(ending))return file
  if(name.endsWith(first))return name+ending.slice(first.length)
  return (name.endsWith(".")?name.slice(0,-1):name)+ending
 }
}
