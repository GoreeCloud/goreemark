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
 padding: 0
 background: Rectangle{color:"#F7F7F7"}
 ColumnLayout{
  anchors.fill: parent; spacing: 0
  Rectangle{
   Layout.fillWidth:true; implicitHeight:header.implicitHeight+24;color:"#C4F2F4"
   ColumnLayout{
    id:header;anchors.left:parent.left;anchors.right:parent.right;anchors.verticalCenter:parent.verticalCenter;anchors.margins:16
    Label{text:"GoreeMark · Document viewer";font.pixelSize:22;font.bold:true;color:"#064D58";Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText}
    Label{text:controller.trust || "Opening local document…";Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText;color:"#064D58"}
    Button{objectName:"backToDocument";visible:controller.selected>0;text:"Back to document";implicitHeight:44;enabled:!controller.busy;onClicked:controller.selectForm(0)}
    Label{visible:controller.error!=="";text:controller.error;Layout.fillWidth:true;wrapMode:Text.Wrap;textFormat:Text.PlainText;color:"#B3261E"}
   }
  }
  Loader{
   Layout.fillWidth:true;Layout.fillHeight:true
   sourceComponent:controller.selected>0?formPage:documentPage
  }
 }
 Component{id:formPage;FormView{controller:root.controller}}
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
       textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;Layout.fillWidth:true;font.pixelSize:18;font.bold:true;color:"#064D58"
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
         default:return textView
        }
       }
      }
      Component{id:textView;Label{
       objectName:"text_"+block.index
       readonly property bool styled: block.item.kind!=="code" && !!block.item.runs && block.item.runs.some(r=>r.bold||r.italic||r.strike||r.code)
       text:styled?root.styledRuns(block.item.runs):(block.item.text || "")
       textFormat:styled?Text.RichText:Text.PlainText;wrapMode:Text.WrapAnywhere
       Accessible.name:block.item.text || ""
       font.pixelSize:block.item.kind==="heading"?24:16;font.bold:block.item.kind==="heading"
       font.family:block.item.kind==="code"?"monospace":Qt.application.font.family
      }}
      Component{id:ruleView;Rectangle{implicitHeight:1;color:"#D2D2D2"}}
      Component{id:formLink;Button{
       objectName:"openForm_"+block.item.index;text:"Open interactive form";implicitHeight:44
       Accessible.name:"Open "+block.item.title
       enabled:controller.ready&&!controller.busy;onClicked:controller.selectForm(block.item.index)
      }}
      Component{id:tableView;GridLayout{
       id:table
       objectName:"table_"+block.index
       readonly property var headers:block.item.headers
       // Enough room for every column, or each value labeled with its header.
       readonly property bool wide:width>=headers.length*110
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
         color:modelData.header?"#E3F4F5":"transparent"
         Label{
          id:content
          objectName:"cell_"+block.index+"_"+cell.index
          anchors.left:parent.left;anchors.right:parent.right;anchors.top:parent.top;anchors.margins:6
          wrapMode:Text.WrapAnywhere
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
          anchors.left:parent.left;anchors.right:parent.right;anchors.bottom:parent.bottom;height:1;color:"#D2D2D2"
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
         Label{Layout.fillWidth:true;text:modelData.label+": "+modelData.value;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText}
         ProgressBar{Layout.fillWidth:true;from:0;to:Math.max(1,...block.item.bars.map(b=>b.value));value:modelData.value;Accessible.name:modelData.label}
        }
       }
      }}
      Component{id:progressView;ColumnLayout{
       Label{text:block.item.value+" / "+block.item.max;textFormat:Text.PlainText}
       ProgressBar{Layout.fillWidth:true;from:0;to:block.item.max;value:block.item.value;Accessible.name:block.item.title}
      }}
      Component{id:quizView;ColumnLayout{
       Repeater{model:block.item.choices;delegate:Label{required property string modelData;required property int index;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText;text:(index+1)+". "+modelData}}
       CheckBox{id:reveal;objectName:"reveal_"+block.index;text:"Reveal answer"}
       Label{visible:reveal.checked;Layout.fillWidth:true;text:"Answer: "+block.item.choices[block.item.answer]+(block.item.explanation?"\n"+block.item.explanation:"");wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText}
      }}
      Component{id:layoutView;GridLayout{
       id:layoutGrid
       columns:width<570?1:Math.min(block.item.tracks,3)
       columnSpacing:12;rowSpacing:12
       Repeater{
        model:block.item.panels
        delegate:ColumnLayout{
         required property var modelData
         Layout.fillWidth:true;Layout.preferredWidth:1;Layout.minimumWidth:0
         Label{Layout.fillWidth:true;text:modelData.title;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere;font.bold:true}
         Repeater{model:modelData.paragraphs;delegate:Label{required property string modelData;Layout.fillWidth:true;text:modelData;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere}}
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
       Label{Layout.fillWidth:true;text:block.item.alt;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText}
       Label{visible:!!block.item.caption;Layout.fillWidth:true;text:block.item.caption||"";wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText}
      }}
      Component{id:calculationView;ColumnLayout{
       Repeater{model:block.item.values;delegate:Label{required property string modelData;Layout.fillWidth:true;text:modelData;textFormat:Text.PlainText;wrapMode:Text.WrapAnywhere}}
      }}
     }
    }
    Item{Layout.preferredHeight:24}
   }
  }
 }
}
