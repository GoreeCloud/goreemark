import QtQuick
import QtQuick.Shapes
Shape{
 id:mark
 required property color ink
 property string kind:"tick"
 implicitWidth:22;implicitHeight:22
 ShapePath{
  strokeColor:mark.ink;strokeWidth:2.2;fillColor:"transparent";capStyle:ShapePath.RoundCap;joinStyle:ShapePath.RoundJoin
  PathSvg{path:({tick:"M4 12 L9 17 L18 6",problem:"M11 3 L20 19 L2 19 Z M11 9 L11 13 M11 16 L11 16.2",next:"M8 5 L14 11 L8 17",back:"M14 4 L7 11 L14 18",close:"M5 5 L17 17 M17 5 L5 17"})[mark.kind]}
 }
}
