import QtQuick
// A small sign. It is a picture and not a Shape: without a graphics card, Qt also paints a Shape that lies
// completely outside of a list, over whatever is there.
Item{
 id:mark
 required property color ink
 property string kind:"tick"
 property real zoom:1
 readonly property string line:({tick:"M4 12 L9 17 L18 6",problem:"M11 3 L20 19 L2 19 Z M11 9 L11 13 M11 16 L11 16.2",next:"M8 5 L14 11 L8 17",back:"M14 4 L7 11 L14 18",close:"M5 5 L17 17 M17 5 L5 17"})[kind]
 // The size is a part of the picture, because Qt does not draw this kind again for another size.
 readonly property int pixels:Math.ceil(22*zoom*Screen.devicePixelRatio)
 readonly property alias status:picture.status
 readonly property alias drawn:picture.implicitWidth
 implicitWidth:22*zoom;implicitHeight:22*zoom
 Image{
  id:picture;anchors.fill:parent;retainWhileLoading:true;Accessible.ignored:true
  source:"data:image/svg+xml,"+encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22" width="'+mark.pixels+'" height="'+mark.pixels+'"><path d="'+mark.line+'" fill="none" stroke="'+mark.ink+'" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>')
 }
}
