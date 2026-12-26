import QtQuick
// GoreeMark's icon. When a save has worked, its page writes itself again, once: the line, the three
// bars, then the tick. It never holds anything up, and it stays still when less movement is asked for.
Item{
 id:mark
 property int size:32
 property bool still:Application.styleHints.accessibility.motionPreference===Qt.MotionPreference.ReducedMotion
 readonly property bool playing:writing.running
 property real line:1;property real first:1;property real second:1;property real third:1;property real down:1;property real up:1
 implicitWidth:size;implicitHeight:size
 function play(){if(!still&&visible)writing.restart()}
 Image{anchors.fill:parent;source:"qrc:/goreemark/com.goreecloud.goreemark.svg";sourceSize:Qt.size(mark.size,mark.size)}
 // The same shapes as in the icon, only while they move.
 Item{
  visible:mark.playing;width:128;height:128;scale:mark.size/128;transformOrigin:Item.TopLeft
  Rectangle{x:32;y:47;width:60;height:60;color:"#FFFFFF"}
  component Bar:Rectangle{property real grown:1;property real full;x:0;y:81-height;width:14;height:Math.max(2,full*grown);radius:Math.min(3.5,height/2);antialiasing:true}
  Bar{x:36;full:14;grown:mark.first;color:"#2A1512"}
  Bar{x:55;full:22;grown:mark.second;color:"#2A1512"}
  Bar{x:74;full:30;grown:mark.third;color:"#C8321F"}
  Rectangle{x:60;y:92;width:28*mark.line;height:8;radius:4;color:"#F3C9C0";antialiasing:true}
  component Stroke:Rectangle{property real drawn:1;property real full;visible:drawn>0;width:6+full*drawn;height:6;radius:3;color:"#C8321F";antialiasing:true}
  Stroke{x:35;y:93;full:7.07;drawn:mark.down;transform:Rotation{origin.x:3;origin.y:3;angle:45}}
  Stroke{x:40;y:98;full:13.45;drawn:mark.up;transform:Rotation{origin.x:3;origin.y:3;angle:-48}}
 }
 SequentialAnimation{
  id:writing
  ScriptAction{script:{mark.line=mark.first=mark.second=mark.third=mark.down=mark.up=0}}
  ParallelAnimation{
   NumberAnimation{target:mark;property:"line";to:1;duration:300;easing.type:Easing.OutCubic}
   SequentialAnimation{PauseAnimation{duration:120}NumberAnimation{target:mark;property:"first";to:1;duration:280;easing.type:Easing.OutCubic}}
   SequentialAnimation{PauseAnimation{duration:240}NumberAnimation{target:mark;property:"second";to:1;duration:280;easing.type:Easing.OutCubic}}
   SequentialAnimation{PauseAnimation{duration:360}NumberAnimation{target:mark;property:"third";to:1;duration:320;easing.type:Easing.OutCubic}}
   SequentialAnimation{PauseAnimation{duration:640}NumberAnimation{target:mark;property:"down";to:1;duration:110}NumberAnimation{target:mark;property:"up";to:1;duration:200;easing.type:Easing.OutQuad}}
  }
 }
}
