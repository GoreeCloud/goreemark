import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
Pane {
 id: root
 required property var controller
 // Only fixed markup assembled from escaped, typed text runs. No author tags,
 // links, image sources, attributes, or author-supplied styles.
 function styledRuns(runs) {
  return runs.map(function(r) {
   let t = r.text.replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;").replace(/'/g,"&#39;").replace(/\n/g,"<br/>")
   if(r.code) t="<tt>"+t+"</tt>"
   if(r.strike) t="<s>"+t+"</s>"
   if(r.italic) t="<i>"+t+"</i>"
   if(r.bold) t="<b>"+t+"</b>"
   return t
  }).join("")
 }
 // Follows the desktop. A host that is always light or dark can set it.
 property bool dark: Application.styleHints.colorScheme===Qt.Dark
 readonly property color canvas: dark?"#161818":"#F7F7F7"
 readonly property color tint: dark?"#242828":"#ECECEC"
 readonly property color ink: dark?"#ECEEEE":"#202020"
 readonly property color soft: dark?"#A9B1B2":"#525252"
 readonly property color accent: dark?"#7FD3DE":"#00697A"
 readonly property color headerTint: dark?"#1E3336":"#E3F4F5"
 readonly property color line: dark?"#3A3F40":"#D2D2D2"
 readonly property color problem: dark?"#FFB4AB":"#B3261E"
 readonly property color caution: dark?"#F5B860":"#8A5000"
 readonly property color good: dark?"#7FD8A0":"#1F6B3B"
 readonly property var asides: ({note:{label:"Note",color:accent},tip:{label:"Tip",color:good},warning:{label:"Warning",color:caution},details:{label:"Details",color:soft}})
 // Larger text, as the desktop asks for it. Headings grow by the same step as the text.
 property real textSize: 1
 function px(n) { return Math.round(n<=16 ? n*textSize : n+16*(textSize-1)) }
 function tall(n) { return Math.round(n+18*(textSize-1)) }
 readonly property Label usual: Label { font: Application.font }
 Binding { target: root; property: "font.pixelSize"; when: root.textSize>1; value: root.px(Math.min(15,usual.fontInfo.pixelSize)) }
 padding: 0
 palette.window: canvas
 palette.base: canvas
 palette.text: ink
 palette.windowText: ink
 palette.button: tint
 palette.buttonText: ink
 palette.mid: soft
 palette.midlight: line
 palette.dark: accent
 palette.highlight: accent
 palette.highlightedText: canvas
 background: Rectangle{color:root.canvas}
 ColumnLayout{
  anchors.fill: parent; spacing: 0
  // One slim line keeps the trust statement in sight without taking space from the page.
  ColumnLayout{
   Layout.fillWidth:true;Layout.leftMargin:16;Layout.rightMargin:16;Layout.topMargin:8;Layout.bottomMargin:8;spacing:4
   Label{objectName:"trust";text:controller.trust || "Opening local document…";Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;color:root.soft}
   Label{visible:controller.error!=="";text:controller.error;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;color:root.problem}
   Button{objectName:"backToDocument";visible:controller.selected>0;text:"Back to document";implicitHeight:root.tall(44);enabled:!controller.busy;onClicked:controller.selectForm(0)}
  }
  Rectangle{Layout.fillWidth:true;implicitHeight:1;color:root.line}
  Loader{
   Layout.fillWidth:true;Layout.fillHeight:true
   sourceComponent:controller.selected>0?formPage:documentPage
  }
 }
 Component{id:formPage;FormView{controller:root.controller;dark:root.dark;textSize:root.textSize}}
 Component{
  id:documentPage
  ScrollView{
   clip:true;contentWidth:availableWidth
   ColumnLayout{
    width:Math.max(0,parent.width);spacing:16
    Item{Layout.preferredHeight:4}
    Repeater{
     model:controller.documentModel.blocks || []
     delegate:ColumnLayout{
      id:block
      required property var modelData
      required property int index
      readonly property var item:modelData
      Layout.fillWidth:true;Layout.leftMargin:16;Layout.rightMargin:16;spacing:8
      Label{
       visible:!!block.item.title
       text:block.item.title || ""
       textFormat:Text.PlainText;wrapMode:Text.Wrap;Layout.fillWidth:true;font.pixelSize:root.px(18);font.bold:true;color:root.accent
      }
      Loader{
       Layout.fillWidth:true
       sourceComponent:{
        switch(block.item.kind){
         case "form":return formLink
         case "table":return tableView
         case "chart":return chartView
         case "progress":return progressView
         case "quiz":return quizView
         case "layout":return layoutView
         case "image":return imageView
         case "calculation":return calculationView
         case "rule":return ruleView
         case "code":return codeView
         case "note":case "tip":case "warning":case "details":return asideView
         default:return textView
        }
       }
      }
      Component{id:textView;Label{
       objectName:"text_"+block.index
       readonly property bool styled: !!block.item.runs && block.item.runs.some(r=>r.bold||r.italic||r.strike||r.code)
       text:styled?root.styledRuns(block.item.runs):(block.item.text || "")
       textFormat:styled?Text.RichText:Text.PlainText;wrapMode:Text.Wrap
       Accessible.name:block.item.text || ""
       font.pixelSize:root.px(block.item.kind==="heading"?24:16);font.bold:block.item.kind==="heading"
      }}
      Component{id:codeView;Rectangle{
       implicitHeight:codeText.implicitHeight+24;color:root.tint
       // The tint shows where code starts and ends, including its spaces.
       Label{
        id:codeText;objectName:"text_"+block.index
        anchors.left:parent.left;anchors.right:parent.right;anchors.top:parent.top;anchors.margins:12
        text:block.item.text.replace(/\n+$/,"");textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;font.family:"monospace";font.pixelSize:root.px(15)
       }
      }}
      // The written label carries the meaning. The colored rule only supports it.
      Component{id:asideView;Item{
       id:aside
       objectName:"aside_"+block.index
       readonly property var look:root.asides[block.item.kind]
       implicitHeight:asideColumn.implicitHeight+4
       Rectangle{width:3;height:parent.height;color:aside.look.color}
       ColumnLayout{
        id:asideColumn
        anchors.left:parent.left;anchors.right:parent.right;anchors.top:parent.top;anchors.leftMargin:14;anchors.topMargin:2;spacing:4
        Label{objectName:"asideLabel_"+block.index;text:aside.look.label;textFormat:Text.PlainText;font.bold:true;font.pixelSize:root.px(15);color:aside.look.color}
        Label{
         objectName:"text_"+block.index
         readonly property var runs:block.item.runs||[]
         readonly property bool styled:runs.some(r=>r.bold||r.italic||r.strike||r.code)
         // Block text ends with the source line break, which would show as an empty line.
         text:styled?root.styledRuns(runs).replace(/(<br\/>)+$/,""):(block.item.text||"").replace(/\n+$/,"")
         textFormat:styled?Text.RichText:Text.PlainText;wrapMode:Text.Wrap;Layout.fillWidth:true;font.pixelSize:root.px(16)
         Accessible.name:aside.look.label+": "+(block.item.text||"").replace(/\n+$/,"")
        }
       }
      }}
      Component{id:ruleView;Rectangle{implicitHeight:1;color:root.line}}
      Component{id:formLink;Item{implicitHeight:root.tall(44);Button{
       objectName:"openForm_"+block.item.index;text:"Open interactive form";width:Math.min(implicitWidth,parent.width);implicitHeight:root.tall(44);leftPadding:16;rightPadding:16
       Accessible.name:"Open "+block.item.title
       enabled:controller.ready&&!controller.busy;onClicked:controller.selectForm(block.item.index)
      }}}
      Component{id:tableView;GridLayout{
       id:table
       objectName:"table_"+block.index
       readonly property var headers:block.item.headers
       // Enough room for every column, or each value labeled with its header.
       readonly property bool wide:width>=headers.length*110*root.textSize
       readonly property var cells:{
        const out=[]
        const cell=(value,runs,column,header)=>out.push({value:value,runs:runs||[],column:column,header:header})
        if(wide||block.item.rows.length===0) headers.forEach((h,i)=>cell(h,(block.item.header_runs||[])[i],i,true))
        block.item.rows.forEach((r,n)=>r.forEach((v,i)=>cell(v,((block.item.row_runs||[])[n]||[])[i],i,false)))
        return out
       }
       columns:wide?headers.length:1;columnSpacing:0;rowSpacing:0
       Repeater{
        model:table.cells
        delegate:Rectangle{
         id:cell
         required property var modelData
         required property int index
         readonly property string label:table.headers[modelData.column]
         readonly property string prefix:table.wide||modelData.header||label===""?"":label+": "
         readonly property bool styled:modelData.runs.some(r=>r.bold||r.italic||r.strike||r.code)
         Layout.fillWidth:true;Layout.fillHeight:true;Layout.preferredWidth:1;Layout.minimumWidth:0
         implicitHeight:content.implicitHeight+12
         color:modelData.header?root.headerTint:"transparent"
         Label{
          id:content
          objectName:"cell_"+block.index+"_"+cell.index
          anchors.left:parent.left;anchors.right:parent.right;anchors.top:parent.top;anchors.margins:6
          wrapMode:Text.Wrap
          font.bold:cell.modelData.header
          text:cell.styled?root.styledRuns([{text:cell.prefix}].concat(cell.modelData.runs)):cell.prefix+cell.modelData.value
          textFormat:cell.styled?Text.RichText:Text.PlainText
          horizontalAlignment:{
           const align=table.wide?(block.item.align||[])[cell.modelData.column]:""
           return align==="right"?Text.AlignRight:align==="center"?Text.AlignHCenter:Text.AlignLeft
          }
          Accessible.name:cell.modelData.header?"Column "+cell.modelData.value:(cell.label===""?"":cell.label+": ")+cell.modelData.value
         }
         Rectangle{
          visible:table.wide||cell.modelData.column===table.headers.length-1
          anchors.left:parent.left;anchors.right:parent.right;anchors.bottom:parent.bottom;height:1;color:root.line
         }
        }
       }
      }}
      Component{id:chartView;ColumnLayout{
       Repeater{
        model:block.item.bars
        delegate:ColumnLayout{
         required property var modelData
         Layout.fillWidth:true
         Label{Layout.fillWidth:true;text:modelData.label+": "+modelData.value;wrapMode:Text.Wrap;textFormat:Text.PlainText}
         ProgressBar{Layout.fillWidth:true;from:0;to:Math.max(1,...block.item.bars.map(b=>b.value));value:modelData.value;Accessible.name:modelData.label}
        }
       }
      }}
      Component{id:progressView;ColumnLayout{
       Label{text:block.item.value+" / "+block.item.max;textFormat:Text.PlainText}
       ProgressBar{Layout.fillWidth:true;from:0;to:block.item.max;value:block.item.value;Accessible.name:block.item.title}
      }}
      Component{id:quizView;ColumnLayout{
       Repeater{model:block.item.choices;delegate:Label{required property string modelData;required property int index;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;text:(index+1)+". "+modelData}}
       CheckBox{id:reveal;objectName:"reveal_"+block.index;text:"Reveal answer"}
       Label{visible:reveal.checked;Layout.fillWidth:true;text:"Answer: "+block.item.choices[block.item.answer]+(block.item.explanation?"\n"+block.item.explanation:"");wrapMode:Text.Wrap;textFormat:Text.PlainText}
      }}
      Component{id:layoutView;GridLayout{
       id:layoutGrid
       columns:width<570*root.textSize?1:Math.min(block.item.tracks,3)
       columnSpacing:12;rowSpacing:12
       Repeater{
        model:block.item.panels
        delegate:ColumnLayout{
         required property var modelData
         Layout.fillWidth:true;Layout.preferredWidth:1;Layout.minimumWidth:0
         Label{Layout.fillWidth:true;text:modelData.title;textFormat:Text.PlainText;wrapMode:Text.Wrap;font.bold:true}
         Repeater{model:modelData.paragraphs;delegate:Label{required property string modelData;Layout.fillWidth:true;text:modelData;textFormat:Text.PlainText;wrapMode:Text.Wrap}}
        }
       }
      }}
      Component{id:imageView;ColumnLayout{
       Image{
        objectName:"image_"+block.index
        visible:!!block.item.data
        Layout.fillWidth:true;Layout.preferredHeight:Math.min(512,Math.max(1,block.item.height||1))
        fillMode:Image.PreserveAspectFit;cache:false
        source:block.item.data?"data:image/png;base64,"+block.item.data:""
        Accessible.name:block.item.alt
       }
       Label{Layout.fillWidth:true;text:block.item.alt;wrapMode:Text.Wrap;textFormat:Text.PlainText}
       Label{visible:!!block.item.caption;Layout.fillWidth:true;text:block.item.caption||"";wrapMode:Text.Wrap;textFormat:Text.PlainText}
      }}
      Component{id:calculationView;ColumnLayout{
       Repeater{model:block.item.values;delegate:Label{required property string modelData;Layout.fillWidth:true;text:modelData;textFormat:Text.PlainText;wrapMode:Text.Wrap}}
      }}
     }
    }
    Item{Layout.preferredHeight:24}
   }
  }
 }
}
