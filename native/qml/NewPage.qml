import QtQuick
import QtQuick.Controls
// The empty part of a new document's page. The signs that GoreeMark is written with come over from the
// writing side, once, and each becomes a part of the page: # the headline, ||| the bars, [ ] the tick.
// Nothing waits for it. It stays still when less movement is asked for, and it ends when it is not seen.
Item{
 id:page
 required property var look
 property bool dark:false
 property bool still:Application.styleHints.accessibility.motionPreference===Qt.MotionPreference.ReducedMotion
 readonly property bool playing:clock.running
 readonly property real lasts:2.8
 // The moment that is shown, in seconds. The end is the resting page.
 property real moment:lasts
 property bool played:false
 // Below the lines above the page and the title.
 readonly property real above:104+56*(look.textSize-1)
 readonly property real room:Math.max(0,height-above)
 readonly property real size:Math.min(width<480?130:150,room-words.implicitHeight-34)
 readonly property color ink:dark?"#F2EDEC":"#2A1512"
 readonly property color red:dark?"#FF8D79":"#C8321F"
 readonly property var glide:[.45,.05,.3,1]
 readonly property var settle:[.2,.8,.25,1]
 function eased(c,part){
  let from=0,to=1,t=part
  for(let i=0;i<16;++i){t=(from+to)/2;if(3*(1-t)*(1-t)*t*c[0]+3*(1-t)*t*t*c[2]+t*t*t<part)from=t;else to=t}
  return 3*(1-t)*(1-t)*t*c[1]+3*(1-t)*t*t*c[3]+t*t*t
 }
 // Steps are [second, value, curve to the next step].
 function along(steps){
  const now=moment
  if(now<=steps[0][0])return steps[0][1]
  for(let i=1;i<steps.length;++i)if(now<steps[i][0]){
   const a=steps[i-1],b=steps[i],part=(now-a[0])/(b[0]-a[0])
   return a[1]+(b[1]-a[1])*(a[2]?eased(a[2],part):part)
  }
  return steps[steps.length-1][1]
 }
 function begin(){if(visible&&!played){played=true;if(!still)clock.restart()}}
 function end(){clock.stop();moment=lasts}
 onVisibleChanged:if(visible)begin();else end()
 onStillChanged:if(still)end()
 Component.onCompleted:begin()
 NumberAnimation{id:clock;target:page;property:"moment";from:0;to:page.lasts;duration:page.lasts*1000}
 Column{
  y:page.above+Math.max(0,(page.room-Math.min(72,page.room*.15)-height)/2)
  width:parent.width;spacing:18
  Item{
   objectName:"newPicture";visible:page.size>=72;Accessible.ignored:true
   width:76*sheet.u;height:100*sheet.u;anchors.horizontalCenter:parent.horizontalCenter
   // The coordinates of the icon times u, so that the page ends as the page of the icon.
   Item{
    id:sheet;readonly property real u:page.size/100
    x:-24*u;y:-14*u;width:128*u;height:128*u
    opacity:page.along([[0,0,page.settle],[.35,1]])
    Image{x:22*sheet.u;y:14*sheet.u;width:80*sheet.u;height:100*sheet.u;source:page.dark?"new-page-dark.svg":"new-page.svg";sourceSize:Qt.size(width,height)}
    component Line:Rectangle{color:page.ink;antialiasing:true}
    // # becomes the headline.
    Item{
     x:sheet.u*page.along([[.45,-78,page.glide],[.6,-62,page.glide],[1.1,0]]);opacity:page.along([[.45,0,page.glide],[.6,1]])
     Repeater{
      model:[41,48.4]
      delegate:Line{
       required property real modelData
       x:(modelData-1.3)*sheet.u;y:26.2*sheet.u;width:2.6*sheet.u;height:16.6*sheet.u;radius:width/2;rotation:10;visible:opacity>0
       opacity:page.along([[1.1,1,page.glide],[1.32,0]]);transform:Scale{origin.y:8.3*sheet.u;yScale:page.along([[1.1,1,page.glide],[1.32,.1]])}
      }
     }
     Repeater{
      model:[-3.6,3.6]
      delegate:Line{
       required property real modelData
       x:36*sheet.u;width:28*sheet.u*page.along([[1.1,.62,page.glide],[1.3,.72,page.settle],[1.6,1]]);height:9*sheet.u*page.along([[1.1,.34,page.glide],[1.3,.7,page.settle],[1.6,1]])
       y:34.5*sheet.u-height/2+modelData*sheet.u*page.along([[1.1,1,page.glide],[1.3,0]]);radius:height/2
      }
     }
    }
    // ||| becomes the bars.
    Item{
     x:sheet.u*page.along([[.9,-86,page.glide],[1.05,-70,page.glide],[1.52,0]]);opacity:page.along([[.9,0,page.glide],[1.05,1]])
     Repeater{
      model:[{x:36,full:14},{x:55,full:22},{x:74,full:30}]
      delegate:Line{
       required property var modelData
       required property int index
       readonly property real wait:.12*index
       width:14*sheet.u*page.along([[1.5+wait,.2,page.glide],[1.68+wait,1.04,page.settle],[2.05+wait,1]])
       height:sheet.u*page.along([[1.5+wait,16,page.glide],[1.68+wait,12.8,page.settle],[2.05+wait,modelData.full]])
       x:(modelData.x+7)*sheet.u-width/2;y:81*sheet.u-height;radius:Math.min(3.5*sheet.u,width/2)
       readonly property real warm:index===2?page.along([[1.74,0],[2,1]]):0
       color:Qt.rgba(page.ink.r+(page.red.r-page.ink.r)*warm,page.ink.g+(page.red.g-page.ink.g)*warm,page.ink.b+(page.red.b-page.ink.b)*warm,1)
      }
     }
    }
    // [ ] becomes the tick, and its line follows.
    Item{
     x:sheet.u*page.along([[1.35,-78,page.glide],[1.5,-62,page.glide],[2,0]]);opacity:page.along([[1.35,0,page.glide],[1.5,1]])*page.along([[2.3,1,page.settle],[2.6,0]])
     visible:opacity>0
     // The strokes meet without covering each other, so that they fade evenly.
     component Bracket:Item{id:bracket;property bool closing:false;y:86.8*sheet.u;width:5.9*sheet.u;height:18.4*sheet.u
      Line{x:bracket.closing?bracket.width-width:0;width:2.4*sheet.u;height:bracket.height}
      Line{x:bracket.closing?0:2.4*sheet.u;width:3.5*sheet.u;height:2.4*sheet.u}
      Line{x:bracket.closing?0:2.4*sheet.u;y:16*sheet.u;width:3.5*sheet.u;height:2.4*sheet.u}
     }
     Bracket{x:sheet.u*(29.8-page.along([[2.3,0,page.settle],[2.6,5]]))}
     Bracket{x:sheet.u*(54.8+page.along([[2.3,0,page.settle],[2.6,5]]));closing:true}
    }
    component Stroke:Rectangle{property real drawn:1;property real full;visible:drawn>0;width:sheet.u*(6+full*drawn);height:6*sheet.u;radius:height/2;color:page.red;antialiasing:true}
    readonly property real tick:page.along([[2.07,0,page.settle],[2.4,1]])*20.52
    Stroke{x:35*sheet.u;y:93*sheet.u;full:7.07;drawn:Math.min(1,sheet.tick/7.07);transform:Rotation{origin.x:3*sheet.u;origin.y:3*sheet.u;angle:45}}
    Stroke{x:40*sheet.u;y:98*sheet.u;full:13.45;drawn:Math.max(0,(sheet.tick-7.07)/13.45);transform:Rotation{origin.x:3*sheet.u;origin.y:3*sheet.u;angle:-48}}
    Rectangle{x:60*sheet.u;y:92*sheet.u;height:8*sheet.u;radius:height/2;width:28*sheet.u*page.along([[2.4,.05,page.settle],[2.45,.2,page.settle],[2.8,1]]);opacity:page.along([[2.4,0,page.settle],[2.45,1]]);color:page.dark?"#6E3D34":"#F3C9C0";antialiasing:true}
   }
  }
  Label{
   id:words;objectName:"newWords";visible:page.look.textSize===1||page.room>=implicitHeight;width:parent.width;leftPadding:20;rightPadding:20;horizontalAlignment:Text.AlignHCenter;wrapMode:Text.Wrap
   text:"Your page appears here as you write.";textFormat:Text.PlainText;font.pixelSize:Math.round(15*page.look.textSize);color:page.look.soft
  }
 }
}
