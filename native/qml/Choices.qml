import QtQuick
import QtQuick.Layouts
// Buttons side by side, or one below the other when their words need the room.
GridLayout{
 id:choices
 property bool equal:false
 property real room:width
 readonly property var sizes:{const out=[];for(const c of children)if(c.visible)out.push(c.implicitWidth);return out}
 readonly property real needed:equal?Math.max(0,...sizes)*sizes.length+columnSpacing*(sizes.length-1):sizes.reduce((a,b)=>a+b,columnSpacing*(sizes.length-1))
 readonly property bool stacked:sizes.length>1&&needed>room
 columns:stacked?1:Math.max(1,sizes.length)
 uniformCellWidths:equal;columnSpacing:8;rowSpacing:8
}
