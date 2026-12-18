// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 伾=u16;type Z=u32;type Q=u64;type 伕=u128;type 亶=i32;type C=i64;type 乳=f64;type O=bool;type 乥=String;type 九=Instant;type K<T>=Vec<T>;type
M<T>=Option<T>;use std::cell::RefCell as 伿;use std::cmp::Ordering::Equal as 侽;use std::cmp::Ordering::Greater as 侾;use std::cmp::Ordering::Less as 便;use
std::cmp::Reverse as 伖;use std::env::var as 关;use std::sync::OnceLock as 兴;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const
偵:O=true;fn 儀(j:&I,q:F,伹:C,丷:G,乑:C)->O{let 丁=j.两();let 乊=1-丁;let 們=偵&&乑<=j.下(乊)+2*j.両(乊).max(0);let 伔=G::q(q)|G::q(q).丒();if!們&&(伔&丷).is_empty(){return
false;}let(x,y)=亐(q);let mut 丬=j.clone();if!丬.乏(L::云{x,y}){return false;}if 侷(&丬,丁)<伹{return true;}們&&佘(&丬,乊,false,T[丁])>乑}const 傟:J=2;const 傯:J=1;const
健:J=2;const 停:O=false;fn 债(j:&I,乊:F)->[C;P]{僟(j,乊,乶(j,乊))}fn 俸(丩:G,以:&[C;P])->G{let 仁=丩.iter().map(|q|以[q]).max();let mut 与=G::U;for q in 丩.iter(){if Some(以[q])==仁{与.丧(q);}}与}fn
僤(j:&I,丁:F,儒:G,q:F)->O{let 估=!j.丘(丁).三(q)&&!j.丘(1-丁).三(q);估&&(G::q(q).丒()&儒.专(j.丘(丁))).is_empty()}const 傇:F=4;const 俄:F=5;#[derive(Clone)]enum 丿{仵(L),仉(K<L>),}impl
丿{fn 丆(&self)->&[L]{match self{丿::仵(世)=>std::slice::from_ref(世),丿::仉(丆)=>丆,}}}fn 亐(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 倈(j:&I,万:&mut Vec<丿>){万.clear();if
j.丛().is_some(){return;}let 丁=j.两();let 乻=j.串().亢();let mut 乀=[G::U;4];let 伢=j.佚(丁);for 七 in 1..=乻{乀[F::from(七)]=伢[F::from(七)-1];}for 丏 in j.亘().iter(){let
Some((严,七))=j.仜(丏)else{continue;};let 个=G::q(丏).丒()&乀[F::from(七)];for 乜 in 个.iter(){let(x,y)=亐(乜);万.push(丿::仵(L::些{严,x,y}));}}let 下=j.下(丁);let 丂=j.丂(丁);let
丮=j.仪(丁);let 兠=match 傟{0=>丮,1=>{let 传=j.map().丕.专(丂).丒()&丂;丮.专(丂)|传}_=>丮.专(丂),};for 七 in 1..=乻{let 上=10*C::from(七);if 下<上{break;}let mut 丙=兠&乀[F::from(七)];for
儔 in 1..七{丙=丙.专(乀[F::from(儔)]);}let 克=停&&七==1&&j.乂()>=佉;for q in 丙.iter(){if 克&&僤(j,丁,乀[1],q){continue;}let(x,y)=亐(q);万.push(丿::仵(L::事{七,x,y}));}}if 下>=亨{let
丼=j.丘(丁)&丮&j.仏();if j.串().低(){let mut 丩=丼&j.map().丩;if 丩.count()>=2{丩=俸(丩,&债(j,1-丁));}for q in 丩.iter(){let(x,y)=亐(q);万.push(丿::仵(L::亩{x,y}));}}if j.串().伝(){let
传=j.map().丕.专(j.丘(丁)).丒();let 丙=(丼&传).专(j.map().丩);let 丷=丷(j,1-丁);let 伹=C::from((丷&j.丂(丁)).count());let 乑=佘(j,1-丁,false,T[丁]);let 举={G::U};for q in 丙.iter().filter(|&q|{let
伔=G::q(q)|G::q(q).丒();!(伔&举).is_empty()||儀(j,q,伹,丷,乑)}){let(x,y)=亐(q);万.push(丿::仵(L::云{x,y}));}}}let 僿=match 傯{1=>亨,2=>10,_=>C::MAX,};if 下>=僿{let 丷=丷(j,1-丁);let
估=j.map().丕.专(j.丘(丁)|j.丘(1-丁));for 丏 in(j.亘()&丷).iter(){let Some((严,七))=j.仜(丏)else{continue;};let 个=G::q(丏).丒()&乀[F::from(七)]&估;let(侚,供)=亐(丏);let 企={if
j.map().丩.三(丏){continue;}L::云{x:侚,y:供}};for 乜 in 个.iter(){let(x,y)=亐(乜);万.push(丿::仉(vec![L::些{严,x,y},企]));}}}if 下>=亨&&j.串().伝(){僴(j,&乀,万);}for 丱 in 俻(j,俄,下,傇){if
丱.丆.len()>1{万.push(丿::仉(丱.丆));}}if let Some(乑)=侐(j,T[1-丁],下){if 乑.丆.len()>1{万.push(丿::仉(乑.丆));}}}fn 僴(j:&I,乀:&[G;4],万:&mut Vec<丿>){let 丁=j.两();let 乊=1-丁;let
丷=丷(j,乊);let 丯=j.丘(丁);let 东=j.丘(乊);let 传=东.丒();let 丩=j.map().丩;for 丏 in(j.亘()&丷&j.丂(丁)).iter(){if 丩.三(丏){continue;}let Some((严,七))=j.仜(丏)else{continue;};let
働=j.map().乓(丏,T[乊]);let 个=G::q(丏).丒()&乀[F::from(七)];let(侚,供)=亐(丏);for 乜 in 个.iter(){let 侊=match 健{1=>丯.三(乜)&&j.map().乓(乜,T[乊])>働,2=>丯.三(乜)&&传.三(乜),_=>丯.三(乜)||(东.三(乜)&&乜!=T[乊]),};if!侊{continue;}let(x,y)=亐(乜);万.push(丿::仉(vec![L::些{严,x,y},L::云{x:侚,y:供},]));}}}const
俗:F=1<<10;const 侇:F=40;type 偤=([Q;侇],K<仳>);thread_local!{static 促:RefCell<K<M<偤>>> =RefCell::new(vec![None;俗]);}fn 俻(j:&I,亡:F,丫:C,丐:F)->K<仳>{let(亯,hash)=亯(j,亡,丫,丐);let
产=(hash as F)&(俗-1);let 侞=促.with(|c|match&c.borrow()[产]{Some((k,丶))if*k==亯=>Some(丶.clone()),_=>None,});if let Some(丶)=侞{return 丶;}let 丶=僠(j,亡,丫,丐);促.with(|c|c.borrow_mut()[产]=Some((亯,丶.clone())));丶}fn
亯(j:&I,亡:F,丫:C,丐:F)->([Q;侇],Q){let 丁=j.两();let 亲=1-丁;let 倿=j.丄(丁).专(j.丂(丁));let 亻=j.丄(亲)|倿;let mut k=[0u64;侇];let mut i=0;let mut 乢=|b:G|{k[i..i+3].copy_from_slice(&b.仲());i+=3;};乢(j.丘(亲));乢(j.丂(亲));乢(j.丄(亲));for
七 in 1..=3u8{乢(j.亴(七)&亻);}乢(j.並());乢(j.乫());乢(j.丘(丁));乢(j.丂(丁));乢(倿);乢(j.map().丕);k[36]=j.下(丁)as Q;k[37]=j.両(丁)as Q;k[38]=丫 as Q;let 丛=match j.丛(){None=>0,Some(乞::佄)=>1,Some(乞::亅(似))=>2+似
as Q,};k[39]=丁 as Q|(j.串()as Q)<<2|丛<<8|(亡 as Q)<<16|(丐 as Q)<<32;let mut h:Q=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
佉:Z=9;const 俒:J=2;const 傻:C=5;fn 乶(j:&I,一:F)->G{侧(j,一,俒)}fn 侧(j:&I,一:F,丏:J)->G{let mut 乶=G::U;if 丏>3{return 乶;}for 七 in 丏.max(1)..=3{乶|=j.亴(七);}乶&j.丄(一)&j.丂(一)}fn
丷(j:&I,乚:F)->G{let 丫=j.下(乚)+j.両(乚);儵(j,乚,乶(j,乚),丫)}fn 仧(j:&I,一:F)->G{丷(j,1-一)&j.丂(一)}fn 侷(j:&I,一:F)->C{C::from(仧(j,一).count())}const 俑:C=4;fn 儚(丙:C)->C{丙/俑}const
傒:C=100;fn 並(j:&I,一:F,仧:G)->C{let 丂=j.丂(一);let 代=j.並()&丂;let safe=C::from(代.专(仧).count());let 举=C::from((代&仧).count());let 丙=C::from(丂.count());let 俦=if
j.乂()<=偡{丙/偠+偟}else{儚(丙)};俦*safe+俦*傒*举/100}fn 偃(j:&I,一:F)->C{{return 0;}}const 偡:Z=15;const 偟:C=6;const 偠:C=俑;const 傪:C=2;const 傫:J=3;fn 偌(j:&I,一:F)->C{let
丂=j.丂(一);let 乊={j.丂(1-一)};let[a,b,c]=丂.仲();let[e,f,g]=乊.仲();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^一
as Q).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let 丈=(hash as F)&(俜-1);僅.with(|亸|{let mut 亸=亸.borrow_mut();let 产=&mut 亸[丈];if 产.0==丂&&产.1==乊&&产.2==一
as J+1{return 产.3;}let 且={let 丕=j.map().丕;let mut 丮=乊&丕;for _ in 0..傫{丮=(丮|丮.丒())&丕;}八(丂,T[一],丮)};*产=(丂,乊,一 as J+1,且);且})}const 俜:F=1<<15;thread_local!{static
僅:伿<K<(G,G,J,C)>> =伿::new(vec![(G::U,G::U,0,0);俜]);}fn 倥(丂:G)->G{let n=丂.佮();let s=丂.佯();let e=丂.倵();let w=丂.倶();let 償=e.佮();let 儢=w.佮();let 兀=e.佯();let
兔=w.佯();let 儉=[n&償&e,e&兀&s,s&兔&w,w&儢&n];let 仇=|a:G,b:G|(a|b).专(a&b);let 俟=|[a,b,c,d]:[G;4]|{let(倯,俩)=(仇(a,b),a&b);let(倰,俫)=(仇(c,d),c&d);let t=倯&倰;let 俪=仇(俩,俫);(仇(倯,倰),仇(俪,t),(俩&俫)|(t&俪))};let(儁,倌,儂)=俟([n,e,s,w]);let(僪,俾,僫)=俟(儉);let
俣=僪.专(儁);let 偑=仇(倌,俾);let 僡=仇(偑,俣);let 僎=俾.专(倌)|俣.专(偑);let 僢=仇(仇(儂,僫),僎);丂&(僡|僢)}fn 八(丂:G,买:F,丮:G)->C{if!丂.三(买){return 0;}let 乪=丂.count();let mut 之=(倥(丂)&丮).专(G::q(买));let
mut 亖=0i64;let mut 仁=0i64;let mut 俞=|临:G|{let 丱=C::from(乪-1-临.count());if 丱>0{亖+=4;仁=仁.max(4*丱);}};let mut 主=G::q(买);while!之.is_empty(){let 亟=(主.丒()&丂).专(主);if
亟.is_empty(){for _ in 之.iter(){俞(主);}break;}for v in(亟&之).iter(){let 乩=丂.专(G::q(v));let mut 临=主;loop{let 丅=(临|临.丒())&乩;if 丅==临{break;}临=丅;}俞(临);}之=之.专(亟);主|=亟;}let
且=(亖+仁)/4;debug_assert_eq!(且,公(丂,买,丮));且}fn 公(丂:G,买:F,丮:G)->C{if!丂.三(买){return 0;}let 乪=丂.count();let mut 亖=0i64;let mut 仁=0i64;for v in(倥(丂)&丮).iter(){if
v==买{continue;}let 乩=丂.专(G::q(v));let mut 临=G::q(买);loop{let 丅=(临|临.丒())&乩;if 丅==临{break;}临=丅;}let 丱=C::from(乪-1-临.count());if 丱>0{亖+=4;仁=仁.max(4*丱);}}(亖+仁)/4}fn
兄(j:&I,一:F)->C{傪*(偌(j,1-一)-偌(j,一))}fn 俼(j:&I,一:F)->C{if j.下(一)+j.両(一)>=0{return 0;}侻(j,j.丄(一)&j.丂(一))}const 傆:C=15;const 僃:[C;2]=[3,1];const 僁:[C;2]=[4,20];fn
仰(j:&I,一:F)->[C;2]{let 丄=j.丄(一)&j.丂(一);[2,3].map(|七|C::from((丄&j.亴(七)).count()))}fn 偂(j:&I,一:F)->C{let[偉,侸]=仰(j,一);let 俤=|七:F|(3-僃[七])*僁[七];-傆*偉+俤(0)*偉+俤(1)*侸}const
側:C=0;const 偷:C=2;const 偶:C=100;fn 倻(伉:C)->C{if 伉<0{return 0;}側+偷*伉.min(偶)/2}const 侂:J=2;const 偺:C=2;const 俎:C=4;const 偹:J=3;fn 亿(j:&I,一:F)->C{let 丕=j.map().丕;let
mut 丄=G::U;for 七 in 1..=偹.min(3){丄|=j.亴(七);}let 丄=丄&j.丄(一)&j.丂(一);let mut 仆=丕.专(j.丘(一));let mut 亻=G::U;let mut 个=0;for 乓 in 1..=俎{仆=(仆|仆.丒())&丕;let 仑=(丄&仆).专(亻);个+=(乓-1)*C::from(仑.count());亻|=仑;}个+=俎*C::from(丄.专(亻).count());偺*个}const
傶:C=2;const 傳:Z=9;const 傲:C=3;const 傴:O=false;const 債:C=0;fn 佲(j:&I,一:F)->C{兓(j,一,(傶,傳,傲,傴,債),)}fn 兓(j:&I,一:F,(丟,丏,亹,企,倠):(C,Z,C,O,C),)->C{if 丟==0||j.乂()<丏{return
0;}let 丕=j.map().丕;let mut 丄=j.丄(一)&j.丂(一)&j.亴(1);if 企{let mut 丮=j.丄(1-一);for _ in 0..2{丮=(丮|丮.丒())&丕;}丄=丄.专(丮);}if 丄==G::U{return 0;}let 偅=j.乿(一,1).专(j.丘(一));let
儻=j.丘(一)|偅;let mut 仆=偅;let mut 亻=G::U;let mut 个=0;let mut 倡=0;for 乓 in 1..亹{仆=(仆|仆.丒())&儻;let 仑=(丄&仆).专(亻);个+=(乓-1)*C::from(仑.count());if 乓==1&&倠!=0&&一==j.两(){倡=C::from((仑&j.亘()).count());}亻|=仑;}个+=(亹-1)*C::from(丄.专(亻).count());丟*个+倠*倡}fn
亽(j:&I,一:F)->C{{return 0;}}fn 俹(j:&I,一:F)->C{{return 0;}}fn 倹(j:&I,一:F,仧:G)->C{{return 0;}}const 偾:C=5;const 偿:C=6;fn 仕(j:&I,一:F)->C{if j.乂()<佉{return
0;}let 儨=j.丄(一)&j.丂(一)&j.亴(1);偿*(C::from(儨.count())-偾).max(0)}const 僄:C=8;fn 习(j:&I,一:F)->(G,G){let 丂=j.丂(一);let 亞=丂&j.丘(1-一).丒();let 乫=j.乫()&丂;(亞,亞&(乫|乫.丒()))}fn
偋(j:&I,一:F)->C{僄*C::from(习(j,一).1 .count())}const 偫:C=4;const 偪:C=0;const 偬:Z=14;const 偩:C=2;fn 仱(j:&I,一:F)->C{{return 0;}}struct 俍{丕:G,乺:G,书:G,}thread_local!{static
偭:伿<M<俍>> =const{伿::new(None)};}fn 僻(j:&I)->(G,G){偭.with(|q|{let mut 乤=q.borrow_mut();let 丕=j.map().丕;if 乤.as_ref().is_none_or(|z|z.丕!=丕){let 仮=仮(j);let
mut 乺=G::U;for c in 丕.iter(){if 仮[c]<=偩{乺.丧(c);}}*乤=Some(俍{丕,乺,书:佥(j),});}乤.as_ref().map_or((G::U,G::U),|z|(z.乺,z.书))})}fn 仐(j:&I,一:F)->C{if j.乂()>偬{return
0;}let(乺,书)=僻(j);let mut 乪=0;let 丣=|也:G|C::from(也.count());let(为,东)=(j.丂(一),j.丂(1-一));乪+=偫*(丣(为&乺)-丣(东&乺));乪+=偪*(丣(为&书)-丣(东&书));乪}fn 僷(j:&I,一:F)->C{{return
0;}}const 傁:C=20;const 傂:M<Z> =Some(30);const 傀:M<Z> =Some(30);fn 倆(j:&I,一:F)->C{let 侸=j.丄(一)&j.丂(一)&j.亴(3);C::from((侸&j.丂(1-一).丒()).count())}fn 儋(j:&I,一:F)->C{let
丼=j.map().丕.专(j.丘(0)|j.丘(1)).count();let 举=|價:M<Z>|價.is_some_and(|僌|丼<=僌);let mut 仫=0;if 举(傂){仫+=倆(j,一);}if 举(傀){仫-=倆(j,1-一);}傁*仫}const 俙:F=17;const 僆:[C;俙]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn
亍(併:C,伒:C)->C{if 伒==100{併}else{併*伒/100}}fn 僮(j:&I,一:F)->C{let(亯,hash)=僯(j,一);let 产=(hash as F)&(俊-1);let 侞=俉.with(|亸|{let 亸=亸.borrow();let(k,v)=&亸[产];(*k==亯).then_some(*v)});if
let Some(且)=侞{return 且;}let 且=僰(j,一,&僆);俉.with(|亸|亸.borrow_mut()[产]=(亯,且));且}const 俊:F=1<<12;const 佅:F=45;thread_local!{static 俉:伿<K<([Q;佅],C)>> =伿::new(vec![([Q::MAX;佅],0);俊]);}fn
僯(j:&I,一:F)->([Q;佅],Q){let mut k=[0u64;佅];let mut i=0;let mut 乢=|b:G|{k[i..i+3].copy_from_slice(&b.仲());i+=3;};for s in 0..2{乢(j.丘(s));乢(j.丂(s));乢(j.丄(s));}for
七 in 1..=3u8{乢(j.亴(七));}乢(j.並());乢(j.乫());乢(j.亘());乢(j.map().丕);乢(j.map().丩);k[39]=j.下(0)as Q;k[40]=j.下(1)as Q;k[41]=j.両(0)as Q;k[42]=j.両(1)as Q;k[43]=(一
as Q)|(j.两()as Q)<<2|(j.串()as Q)<<4|Q::from(j.乂())<<8;let 丛=match j.丛(){None=>0,Some(乞::佄)=>1,Some(乞::亅(似))=>2+似 as Q,};k[44]=丛;let mut h:Q=0;for w in
k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}#[inline(always)]fn 僰(j:&I,一:F,w:&[C;俙])->C{let 乶=[侧(j,一,侂),侧(j,1-一,侂),];let 倇=俒==侂;let
mut 侭=[G::U;2];let(丠,亰)=if 倇{倁(j,一,||{let(丯,優)=倖(j,一,乶[0]);let(东,兗)=倖(j,1-一,乶[1]);侭=[優,兗];[丯,东]})}else{僱(j,一,乶)};let 值=倻(亰[0])-倻(亰[1]);if j.丛().is_some(){return
丠+值;}let mut 丠=丠+亍(值,w[6]);if w[..6].iter().any(|&x|x!=100){let 丯=侱(j,一);let 东=侱(j,1-一);for i in 0..5{let 佩=丯[i]-东[i];丠+=亍(佩,w[i])-佩;}let 倦=佪(亰[0])-佪(亰[1]);丠+=亍(倦,w[5])-倦;}let(丯,东)=if
倇{(侭[1]&j.丂(一),侭[0]&j.丂(1-一),)}else{(仧(j,一),仧(j,1-一))};let 伹=C::from(东.count())-C::from(丯.count());丠-佲(j,一)+佲(j,1-一)-亽(j,一)+亽(j,1-一)-俹(j,一)+俹(j,1-一)-仕(j,一)+仕(j,1-一)-偃(j,一)+偃(j,1-一)+倹(j,一,丯)-倹(j,1-一,东)+亍(-2*俼(j,一)+2*俼(j,1-一),w[7])+亍(兄(j,一),w[8])+亍(偂(j,一)-偂(j,1-一),w[9],)+亍(-亿(j,一)+亿(j,1-一),w[10])+亍(傻*
伹/4,w[11])+亍(並(j,一,丯)-並(j,1-一,东),w[12],)+亍(偋(j,一)-偋(j,1-一),w[13])+亍(仐(j,一),w[14])+亍(仱(j,一),w[15])+亍(僷(j,一),w[16])+儋(j,一)}const 傑:Z=16;const 偼:J=0;const
偢:J=0;const 偣:Z=20;const 傭:J=0;fn 倂(丑:Z)->O{(佉..=偣).contains(&丑)}fn 儇(丑:Z)->O{(佉..=傑).contains(&丑)}fn 儽(j:&I)->G{let 丁=j.两();(j.丂(丁)&j.仏()&j.map().丩).专(丷(j,1-丁))}fn
僞(j:&I)->M<F>{let 丩=儽(j);if 丩.is_empty(){return None;}let 以=债(j,1-j.两());俸(丩,&以).iter().next()}fn 兌(j:&I)->(I,K<L>){let mut 丬=j.clone();let mut 並=K::new();{return(丬,並);}}fn
儈(j:&I)->(I,K<L>){let mut 丬=j.clone();let mut 並=K::new();{return(丬,並);}}fn 允(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 住(j:&I,丆:&[L])->M<I>{let
mut 丅=j.clone();丆.iter().all(|&c|丅.乏(c)).then_some(丅)}fn 兞(j:&I,丌:&[L])->K<L>{let 丁=j.两();let mut 丌=丌.to_vec();for i in 0..丌.len(){if!matches!(丌[i],L::云{..}){continue;}let
mut 偏=丌.clone();偏.remove(i);let(Some(偎),Some(偐))=(住(j,&丌),住(j,&偏))else{continue;};if 侷(&偐,丁)>侷(&偎,丁)||佘(&偐,1-丁,false,T[丁])<佘(&偎,1-丁,false,T[丁]){continue;}let
Some(乍)=住(j,&丌[..i]).and_then(|中|僞(&中))else{continue;};let(x,y)=亐(乍);let mut 丹=丌.clone();丹[i]=L::亩{x,y};if 住(j,&丹).is_some(){丌=丹;}}丌}struct 傹{兹:僀,丄:K<(Z,F,[J;偽])>,}const
佀:F=1;const 傤:F=0;const 俇:M<F> =None;const 偝:乳=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亄{仹,佃,俌,}#[derive(Clone,Copy)]struct 佇{于:Z,了:F,仗:F,仨:亄,丼:O,}const
傔:乳=1000.0;const 偨:伕=50;const 傅:乳=4000.0;const 傄:M<佇> =Some(佇{于:100,了:2,仗:2,仨:亄::仹,丼:true,});const 傖:M<(C,F)> =Some((15,99));const 傏:F=8*佀;const 傣:F=3*佀;const
傈:F=32*佀;const 傥:Q=300*佀 as Q;const 偛:乳=0.75;const 偱:M<Z> =Some(7);const 偯:O=false;const 偮:C=10;const 偰:Z=6;#[derive(Clone,Copy)]struct 乖{乛:M<九>,丳:M<九>,乒:M<九>,予:Q,}#[derive(Default)]struct
佊{丆:K<L>,侓:F,享:Q,丝:F,丢:F,俯:F,京:F,丠:M<C>,乄:O,偀:O,伵:F,}#[derive(Clone)]struct 乹{丆:K<L>,伤:C,}struct 亜{丆:K<L>,丞:I,first:M<Q>,不:M<K<乹>>,}type 仴=HashMap<Q,C,BuildHasherDefault<使>>;struct
价{丁:F,么:O,丐:乖,享:Q,伂:仴,付:M<K<丿>>,佱:O,乔:M<众>,仾:(F,F),仄:K<(F,C)>,}const 傱:C=0;const 傡:C=25;const 偖:O=true;const 偕:O=false;const 偔:M<J> =None;fn 仄(j:&I,丁:F)->K<(F,C)>{j.丄(1-丁).iter().filter_map(|q|{j.仜(q).map(|(_,七)|(q,10*C::from(七)))}).collect()}fn
儸(仄:&[(F,C)],丞:&I,丁:F)->C{let(丯,东)=(丞.丘(丁),丞.丂(1-丁));仄.iter().filter(|&&(q,_)|丯.三(q)||!东.三(q)).map(|&(_,上)|上).sum()}fn 僓(j:&I,丝:&[乹],万:&mut Vec<丿>){let
仗=丝.iter().map(|乕|乕.丆.as_slice());僔(j,仗,(偖,偕,偔),万,);}fn 僔<'a>(j:&I,仗:impl Iterator<Item=&'a[L]>,(乫,丒,七):(O,O,M<J>),万:&mut Vec<丿>,){let 丁=j.两();let 为=j.丂(丁);let
mut 伩=G::U;for 乕 in 仗{for 世 in 乕{if let L::事{x,y,..}|L::些{x,y,..}=*世{let q=F::from(y)*Y+F::from(x);if 为.三(q){伩|=G::q(q);}}}}if 伩.is_empty(){return;}let
丼=j.仏()&为;let 下=j.下(丁);let 倧=|世:L,万:&mut Vec<丿>|{if!万.iter().any(|a|a.丆()==[世]){万.push(丿::仵(世));}};if 乫&&下>=亨&&j.串().伝(){let mut 丙=伩;if 丒{丙|=伩.丒();}for
q in(丙&丼).专(j.map().丩).iter(){let(x,y)=亐(q);倧(L::云{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.串().亢()){if 下>=10*C::from(七){for q in(伩&丼).iter(){let(x,y)=亐(q);倧(L::事{七,x,y},万);}}}}fn
侌(j:&mut I,丆:&[L])->O{丆.iter().all(|&世|j.乏(世))}fn 亗(丆:&[L])->Q{let mut hash:Q=0xcbf29ce484222325;for 世 in 丆{let(亇,a,b,c)=match*世{L::些{严,x,y}=>(1,Q::from(严),x,y),L::事{七,x,y}=>(2,Q::from(七),x,y),L::亩{x,y}=>(3,0,x,y),L::云{x,y}=>(4,0,x,y),};let
亵=亇|a<<8|Q::from(b)<<40|Q::from(c)<<48;hash=(hash^亵).wrapping_mul(0x0100000001b3);}hash}fn 伜(丞:&I,乕:&[L])->I{let mut 丅=丞.clone();丅.伨();for&世 in 乕{丅.乏(世);}丅.伨();丅}fn
仒(j:&I)->M<K<L>>{let 丁=j.两();let 丗=T[1-丁];let 伓=|丹:&I|丹.丛()==Some(乞::亅(丁));for q in j.亘().iter(){if j.map().乓(q,丗)!=1{continue;}let Some((严,_))=j.仜(q)else{continue;};let(x,y)=亐(丗);let
世=L::些{严,x,y};let mut 丹=j.clone();if 丹.乏(世)&&伓(&丹){return Some(vec![世]);}}let 乑=侐(j,丗,j.下(丁))?;let mut 丹=j.clone();(侌(&mut 丹,&乑.丆)&&伓(&丹)).then_some(乑.丆)}fn
兒(j:&I,一:F,乬:C)->O{let 上=俶(j,一,j.丄(一),T[1-一]);上!=乴&&j.下(一)+乬*j.両(一)>=上}fn 偁(j:&I)->O{let 丁=j.两();{return false;}}impl 价{fn 俧(&self,丞:&I)->O{self.佱&&丞.丛()!=Some(乞::亅(self.丁))&&!兒(丞,self.丁,傱)}fn
亁(&self)->O{self.享>=self.丐.予||self.丐.乛.is_some_and(|t|九::now()>=t)}fn 丠(&mut self,丞:&I,丝:&[乹],伡:C)->C{self.享+=1;self.佫(丞,丝,伡)}fn 佫(&self,丞:&I,丝:&[乹],伡:C)->C{let
l=self;if 丞.丛()==Some(乞::亅(l.丁)){return 仢;}let 亼=l.亼(丞);if 丝.is_empty(){return l.且(丞).saturating_add(亼);}let 伡=伡.saturating_sub(亼);let mut 仟=C::MAX;for
乕 in 丝{仟=仟.min(l.且(&伜(丞,&乕.丆)));if 仟<=伡{break;}}仟.saturating_add(亼)}fn 亼(&self,丞:&I)->C{if self.仄.is_empty(){return 0;}儸(&self.仄,丞,self.丁)*傡/100}fn 且(&self,j:&I)->C{let
佐=僮(j,self.丁);match&self.乔{Some(乔)if j.丛().is_none()=>佐+乔.併(j,self.丁),_=>佐,}}fn 佰(&self,买:&I,乆:&I)->M<傹>{{None}}fn 俠(&self,乮:&mut Vec<丿>){if let Some(乔)=&self.乔{for
儮 in&乔.伵{乮.push(丿::仉(儮.clone()));}}}#[allow(clippy::too_many_arguments)]fn 儭(&mut self,乆:&I,份:C,乮:&[丿],义:&[(C,F)],乵:&mut[O],丝:&[乹],仿:&mut 仴,侢:O,)->(M<(F,I,C)>,O){let
mut 与=None;let mut 佑=份;for&(佧,丈)in 义{if 乵[丈]{continue;}if 侢&&佧!=C::MAX&&佧<=佑-份{return(与,true);}if self.亁(){return(与,false);}乵[丈]=true;let 丆=乮[丈].丆();let
mut 丅=乆.clone();if!侌(&mut 丅,丆)||self.俧(&丅){仿.insert(亗(丆),C::MIN/4);continue;}let 丠=self.丠(&丅,丝,佑);仿.insert(亗(丆),丠-份);if 丠>佑{佑=丠;与=Some((丈,丅,丠));}}(与,false)}fn
佔(&mut self,买:&I,丝:&[乹],伞:&[Q],僚:O)->亜{let l=self;let mut first=None;let mut 乆=买.clone();let mut 丆=K::new();let mut 份=l.丠(&乆,丝,C::MIN);let mut 仿=仴::default();let
mut 乮=K::new();let mut 义=K::new();while 乆.丛().is_none()&&!l.亁(){if 丆.is_empty()&&僚{match&l.付{Some(付)=>乮.clone_from(付),None=>{倈(&乆,&mut 乮);if let Some(乔)=l.乔.as_ref().filter(|g|g.儤){乮.push(丿::仉(乔.丌.clone()));}l.俠(&mut
乮);l.付=Some(乮.clone());}}}else{倈(&乆,&mut 乮);l.俠(&mut 乮);}僓(&乆,丝,&mut 乮);let 佰=l.佰(买,&乆);义.clear();for(丈,亝)in 乮.iter().enumerate(){let k=亗(亝.丆());let 佧=仿.get(&k).or(l.伂.get(&k)).copied();义.push((佧.unwrap_or(C::MAX),丈));}let
mut 侬=false;if!侬{义.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乵=vec![false;乮.len()];if 丆.is_empty(){for(丈,亝)in 乮.iter().enumerate(){乵[丈]=伞.contains(&亗(亝.丆()));}}let
mut 与=None;for 侢 in[true,false]{let(丶,兇)=l.儭(&乆,份,&乮,&义,&mut 乵,丝,&mut 仿,侢,);与=丶;if 与.is_some()||!兇{break;}}let Some((丈,丅,丠))=与 else{break;};if 丆.is_empty(){first=Some(亗(乮[丈].丆()));}丆.extend_from_slice(乮[丈].丆());乆=丅;份=丠;}for(k,亮)in
仿{let 倎=l.伂.entry(k).or_insert(亮);*倎=(*倎).max(亮);}亜{丆,丞:乆,first,不:None,}}fn 仗(&self,丞:&I)->K<K<L>>{let mut 丅=丞.clone();丅.伨();let mut 万=K::new();if 丅.丛().is_some(){return
万;}let 么=丅.两();let 下=丅.下(么);if let Some(乑)=侐(&丅,T[self.丁],下){万.push(乑.丆);}for 丱 in 俻(&丅,俄+傤,下,傣){万.push(丱.丆);}let mut 倉=K::new();僽(&丅,&mut 倉);万.push(倉);let
mut 东=价{丁:么,么:true,丐:乖{予:傥,..self.丐},享:0,伂:仴::default(),付:None,佱:false,乔:None,仾:(0,0),仄:K::new(),};万.push(东.佔(&丅,&[],&[],true).丆);万.retain(|丆|!丆.is_empty());万}fn
信(&self,丞:&I)->K<乹>{self.仗(丞).into_iter().map(|丆|{let 伤=self.且(&伜(丞,&丆));乹{丆,伤}}).collect()}fn 京(&mut self,买:&I,亝:&丿,丝:&[乹])->M<亜>{let mut 丬=买.clone();if!侌(&mut
丬,亝.丆())||self.俧(&丬){return None;}self.享+=1;let 乩=self.佔(&丬,丝,&[],false);let mut 丆=亝.丆().to_vec();丆.extend_from_slice(&乩.丆);Some(亜{丆,丞:乩.丞,first:Some(亗(亝.丆())),不:None,})}fn
伫(&self,丌:&亜,丝:&[乹])->C{let 丠=self.佫(&丌.丞,丝,C::MIN);match&丌.不{Some(不)if!不.is_empty()=>丠.min(self.佫(&丌.丞,不,C::MIN)),_=>丠,}}}impl 价{fn 僦(&mut self,丢:&[亜],乌:&[M<C>],丝:&[乹],(乱,亂):(M<F>,F),丐:乖,乄:&mut
乾,)->M<F>{let 乱=乱?;let 儿=|丈:F|乌[丈].unwrap_or(C::MIN);let mut 义:K<F> =(0..丢.len()).collect();义.sort_by_key(|&丈|伖(儿(丈)));let mut 了:K<F> =义.into_iter().take(亂).collect();if!了.contains(&乱){了.push(乱);}let
mut 亠:K<K<I>> =K::new();for&丈 in&了{let 丌=&丢[丈];let mut 倽=K::new();if 丌.丞.丛().is_none(){let mut 主:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for 乕 in
丝.iter().chain(不){if!主.contains(&乕.丆.as_slice()){主.push(&乕.丆);倽.push(伜(&丌.丞,&乕.丆));}}}亠.push(倽);}let 乪:F=亠.iter().map(K::len).sum();self.仾=(了.len(),乪);let
mut 之=乪;let mut 与:M<(C,O,F)> =None;for(乨,&丈)in 了.iter().enumerate(){let mut 乒=if 亠[乨].is_empty(){self.伫(&丢[丈],丝)}else{C::MAX};for 仨 in&亠[乨]{let 且=self.儍(仨,丐,之,乄);之-=1;乒=乒.min(且);}let
亗=(乒,丈==乱,伖(乨));let 侎=与.is_none_or(|(d,t,r)|亗>(d,t,伖(r)));if 侎{与=Some((乒,丈==乱,乨));}}与.map(|(_,_,乨)|了[乨])}fn 儍(&self,j:&I,丐:乖,之:F,乄:&mut 乾,)->C{if j.丛().is_some(){return
self.且(j);}let 于=之.max(1);let 伇=match 丐.乒{Some(乒)=>{let 亀=九::now();let 仯=乒.saturating_duration_since(亀).div_f64(于 as 乳);乖{乛:Some(亀+仯.mul_f64(0.6)),丳:Some(亀+仯),乒:None,予:Q::MAX,}}None=>乖{乛:None,丳:None,乒:None,予:(丐.予/于
as Q).max(1),},};let 丨=侶(j,伇,乄,None,(None,None));丨.丠.unwrap_or_else(||self.且(j))}}fn 儠(乌:&[M<C>],侯:&[O],(乷,丈):(C,F),丮:C,mut 佤:impl FnMut(F)->C,)->M<F>{let
mut 仼=(佤(丈),丈);for(业,丠)in 乌.iter().enumerate(){let 何=丠.is_some_and(|丠|丠>=乷.saturating_sub(丮));if 业==丈||!何||!侯[业]{continue;}let 且=佤(业);if 且>仼.0{仼=(且,业);}}(仼.1!=丈).then_some(仼.1)}fn
儏(丐:乖,于:Z)->乖{let 亀=九::now();let 佩=乳::from(于)/100.0;let 丱=|t:九|亀+t.saturating_duration_since(亀).mul_f64(佩);乖{乛:丐.乛.map(丱),丳:丐.丳.map(丱),乒:None,予:(伕::from(丐.予)*伕::from(于)/100).max(1)as
Q,}}impl 价{fn 儡(&self,丢:&[亜],乌:&[M<C>],丝:&[乹],(乷,丈):(C,F),(丮,仟):(C,F),)->M<F>{let l=self;let 佤=|丌:&亜|{if 丌.丞.丛()==Some(乞::亅(l.丁)){return 仢;}let 亼=l.亼(&丌.丞);let
不=丌.不.as_deref().unwrap_or(&[]);let mut 仞:K<C> =丝.iter().chain(不).map(|乕|l.且(&伜(&丌.丞,&乕.丆))).collect();if 仞.is_empty(){return l.且(&丌.丞).saturating_add(亼);}仞.sort_unstable();仞.truncate(仟.max(1));let
伏:C=仞.iter().fold(0i64,|a,&v|a.saturating_add(v));(伏/仞.len()as C).saturating_add(亼)};let 侯:K<O> =丢.iter().map(|丌|丌.不.is_some()).collect();儠(乌,&侯,(乷,丈),丮,|i|佤(&丢[i]))}fn
儐(&self,丢:&[亜],乌:&[M<C>],丝:&[乹],(乱,乧):(M<F>,佇),(亭,乄):(乖,&mut 乾),)->M<F>{let 乱=乱?;let 伉=Duration::from_secs_f64(傅/1e6*佷().min(100.0),);let 亭=乖{丳:亭.丳.map(|丳|丳.checked_sub(伉).unwrap_or(丳)),..亭};let
亇=if 乧.仨==亄::佃{亄::佃}else{亄::仹};let mut 义:K<F> =(0..丢.len()).filter(|&丈|丈!=乱&&乌[丈].is_some()).collect();义.sort_by_key(|&丈|伖(乌[丈]));let 了:K<F> =std::iter::once(乱).chain(义).take(乧.了.max(1)).collect();let
mut 亠:K<K<I>> =K::new();for&丈 in&了{let 丌=&丢[丈];let mut 亳:K<(C,I)> =K::new();if 丌.丞.丛().is_none(){let mut 主:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for
乕 in 丝.iter().chain(不){if!主.contains(&乕.丆.as_slice()){主.push(&乕.丆);let 丬=伜(&丌.丞,&乕.丆);亳.push((self.且(&丬),丬));}}}亳.sort_by_key(|(伤,_)|*伤);亳.truncate(乧.仗.max(1));亠.push(亳.into_iter().map(|(_,丬)|丬).collect());}let
乪:F=亠.iter().map(K::len).sum();let 兣=if 乧.丼{伕::from(亭.予)*偨/100}else{伕::from(亭.予)*伕::from(100-乧.于.min(100))/100};let 儙=Duration::from_secs_f64(傔/1e6*佷().min(100.0),);let
僬=(兣/乪.max(1)as 伕).max(1)as Q;let mut 之=乪;let mut 与:M<(C,O,F)> =None;for(乨,&丈)in 了.iter().enumerate(){let mut 乒=if 亠[乨].is_empty(){self.伫(&丢[丈],丝)}else{C::MAX};let
倄=|之:F|match 亭.丳{Some(丳)if 乧.丼=>{丳.saturating_duration_since(九::now()).div_f64(之.max(1)as 乳)>=儙}_=>true,};let mut 亇=亇;let mut 俰=true;if 乧.丼&&亇==亄::仹&&!亠[乨].is_empty()&&!倄(之){if
乧.仨==亄::俌{亇=亄::佃;}else if 乨==0{return None;}else{之-=亠[乨].len();continue;}}for 仨 in&亠[乨]{if 亭.丳.is_some_and(|丳|九::now()>=丳){return 与.map(|(_,_,乨)|了[乨]);}if
亇==亄::仹&&!倄(之){俰=false;之-=1;continue;}let mut 伇=乖{乛:None,丳:None,乒:None,予:僬,};if let Some(丳)=亭.丳{let 亀=九::now();let 仯=丳.saturating_duration_since(亀).div_f64(之.max(1)as
乳);let 乛=if 亇==亄::仹{0.6}else{0.9};伇.乛=Some(亀+仯.mul_f64(乛));伇.丳=Some(亀+仯);伇.予=Q::MAX;}let 且=self.儎(仨,亇,伇,乄);之-=1;乒=乒.min(且);}if!俰{if 乨==0{return None;}continue;}let
亗=(乒,丈==乱,伖(乨));let 侎=与.is_none_or(|(d,t,r)|亗>(d,t,伖(r)));if 侎{与=Some((乒,丈==乱,乨));}}与.map(|(_,_,乨)|了[乨])}fn 儎(&self,j:&I,亇:亄,丐:乖,乄:&mut 乾)->C{if j.丛().is_some(){return
self.且(j);}match 亇{亄::仹=>{let 丨=侶(j,丐,乄,None,(None,None));丨.丠.unwrap_or_else(||self.且(j))}亄::佃|亄::俌=>{if 仒(j).is_some(){return 仢;}let mut 丸=价{丁:self.丁,么:false,丐,享:0,伂:仴::default(),付:None,佱:偁(j),乔:None,仾:(0,0),仄:K::new(),};let
丌=丸.佔(j,&[],&[],true);丸.佫(&丌.丞,&[],C::MIN)}}}}fn 倔(丢:&[亜],丞:&I)->M<K<乹>>{丢.iter().find(|p|p.不.is_some()&&p.丞.儾(丞)).and_then(|p|p.不.clone())}fn 儷(丶:&[乹],丝:&mut
Vec<乹>)->O{let 乐:K<_> =丝.iter().map(|r|r.丆.clone()).collect();for 乕 in 丶{if 丝.iter().any(|r|r.丆==乕.丆){continue;}丝.push(乕.clone());}丝.sort_by_key(|乕|乕.伤);丝.truncate(傏);丝.iter().map(|r|&r.丆).ne(&乐)}fn
侵(j:&I,丐:乖,乄:&mut 乾)->佊{偆(j,丐,乄,None)}fn 偆(j:&I,丐:乖,乄:&mut 乾,乔:M<众>,)->佊{let 偍=儇(j.乂());let 亁=(偢!=0&&倂(j.乂())&&仒(j).is_none()).then(||兌(j)).filter(|(_,並)|!並.is_empty());let
乎=亁.as_ref().map_or(j,|(丬,_)|丬);let 倳=(傭!=0&&倂(j.乂())&&仒(乎).is_none()).then(||允(乎)).filter(|(_,丄)|!丄.is_empty());let 乎=倳.as_ref().map_or(乎,|(丬,_)|丬);let
倒=(偍&&偼!=0&&仒(乎).is_none()).then(||儈(乎)).filter(|(_,並)|!並.is_empty());let 佐=倒.as_ref().map_or(乎,|(丬,_)|丬);let mut 丨=侶(佐,丐,乄,乔,(俇,傄));if let Some((_,並))=倒{丨.丆.splice(0..0,並);}if
let Some((_,丄))=倳{丨.丆.splice(0..0,丄);}if let Some((_,並))=亁{丨.丆.splice(0..0,並);}if 偍&&false{丨.丆=兞(j,&丨.丆);}丨}fn 侶(j:&I,丐:乖,乄:&mut 乾,乔:M<众>,(乒,乧):(M<F>,M<佇>),)->佊{let
丁=j.两();let mut 丨=佊::default();if j.丛().is_some(){return 丨;}if let Some(丆)=仒(j){丨.丆=丆;丨.丠=Some(仢);return 丨;}let 中=|于:乳|match(丐.乛,丐.丳){(Some(乛),Some(丳))=>Some(乛+(丳-乛).mul_f64(于)),_=>None,};if
偱.is_some_and(|丑|j.乂()>=丑){乄.丞();}if 乄.儱(j){let 丆=乄.丑(j,中(0.4));let 僗=丆.iter().any(|世|{matches!(世,L::事{..}|L::亩{..}|L::云{..})});let 亿=偯&&!僗&&j.乂()>=偰&&j.下(丁)>=偮;if!亿{丨.乄=true;丨.丆=丆;return
丨;}乄.丞();}let 亭=丐;let 丐=乧.filter(|乧|!乧.丼).map_or(丐,|乧|儏(丐,乧.于));let 中=|于:乳|match(丐.乛,丐.丳){(Some(乛),Some(丳))=>Some(乛+(丳-乛).mul_f64(于)),_=>None,};let mut
丸=价{丁,么:false,丐:乖{乛:中(偛),..丐},享:0,伂:仴::default(),付:None,佱:偁(j),乔,仾:(0,0),仄:{仄(j,丁)},};let mut 丝=K::new();let mut 丢:K<亜> =K::new();let mut 伞=K::new();let
mut 佛=false;let mut 京:K<丿> =K::new();let mut 乎=丸.乔.as_ref().filter(|g|g.乎).map(|g|丿::仉(g.丌.clone()));while 丨.侓<傈&&(丢.is_empty()||!丸.亁()){let 侳=match 乎.take(){Some(亝)=>丸.京(j,&亝,&丝),None=>None,};let
丌=if let Some(丌)=侳{丌}else if 佛{let Some(亝)=京.pop()else{break;};match 丸.京(j,&亝,&丝){Some(丌)=>丌,None=>continue,}}else{丸.佔(j,&丝,&伞,true)};丨.侓+=1;let 倱=丢.iter().any(|p|p.丆==丌.丆);let
first=丌.first;let 倾=丸.亁();let mut 丌=丌;let mut 倛=false;if!倾&&!倱{let 丶=倔(&丢,&丌.丞).unwrap_or_else(||丸.信(&丌.丞));倛=儷(&丶,&mut 丝);丌.不=Some(丶);}if!倱{丢.push(丌);}if
倾{break;}if!倛&&!佛{match first{Some(first)=>伞.push(first),None=>{佛=true;京=丸.付.clone().unwrap_or_default();京.retain(|a|!伞.contains(&亗(a.丆())));let 佰=丸.佰(j,j);let
亮=|a:&丿|{丸.伂.get(&亗(a.丆())).copied().unwrap_or(C::MIN)};let mut 侬=false;if!侬{京.sort_by_key(亮);}}}}}let 僭=!丸.亁();丨.京=F::from(佛);丨.享=丸.享;丨.丝=丝.len();丨.丢=丢.len();let
価=||丐.丳.is_some_and(|t|九::now()>=t);let mut 乌:K<M<C>> =vec![None;丢.len()];for 丈 in(0..丢.len()).rev(){if 丈+1<丢.len()&&価(){break;}乌[丈]=Some(丸.伫(&丢[丈],&丝));}let
们=|乌:&[M<C>]|{let mut 与:M<(C,F)> =None;for(丈,丠)in 乌.iter().enumerate().rev(){if let Some(丠)=*丠{if 与.is_none_or(|(乷,_)|丠>乷){与=Some((丠,丈));}}}与};let mut
与=们(&乌);丸.丐.乛=丐.丳;while let Some((_,丈))=与{if 丢[丈].不.is_some()||価(){break;}let 丶=倔(&丢,&丢[丈].丞).unwrap_or_else(||丸.信(&丢[丈].丞));丢[丈].不=Some(丶);丨.俯+=1;乌[丈]=Some(丸.伫(&丢[丈],&丝));与=们(&乌);}if
let(Some((丮,仟)),Some((乷,丈)))=(傖,与){if!価(){if let Some(业)=丸.儡(&丢,&乌,&丝,(乷,丈),(丮,仟)){与=Some((乌[业].unwrap_or(C::MIN),业));}}}if let Some(乧)=乧.filter(|乧|!乧.丼||僭){let
乱=与.map(|(_,丈)|丈);let 仼=丸.儐(&丢,&乌,&丝,(乱,乧),(亭,乄));if let Some(丈)=仼{与=Some((乌[丈].unwrap_or(C::MIN),丈));}}else if let Some(亂)=乒{let 侳=九::now();for(丈,丠)in
乌.iter_mut().enumerate(){丠.get_or_insert_with(||丸.伫(&丢[丈],&丝));}与=们(&乌);let 乱=与.map(|(_,丈)|丈);let 侕=丸.僦(&丢,&乌,&丝,(乱,亂),丐,乄);if let Some(丈)=侕{与=Some((乌[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乂(),丸.仾.0,丸.仾.1,J::from(侕.is_some()&&侕!=乱),侳.elapsed
().as_secs_f64()*1000.0);}丨.丠=与.map(|(丠,_)|丠);if let Some((_,丈))=与{丨.偀=丸.乔.as_ref().is_some_and(|g|!g.丌.is_empty()&&丢[丈].丆.starts_with(&g.丌));丨.伵=丸.乔.as_ref().map_or(0,|g|{g.伵.iter().filter(|p|p.iter().all(|c|丢[丈].丆.contains(c))).count()});let
mut 乙=j.clone();for&世 in&丢[丈].丆{if 乙.乏(世){丨.丆.push(世);}}}丨}fn 儰(丐:&dyn Fn(九,Z)->乖,mut 乄:乾,侠:impl BufRead,佨:impl Write,)->Result<(),乥>{let mut 儼=俓::default();乬(侠,佨,|伄,亚,丑,乎|match
I::read(伄,亚,亓::佻,丑){Ok(j)=>{let 亟=乔(&j,&mut 儼);let 丨=match 亟{Some(乔)=>{偆(&j,丐(乎,丑),&mut 乄,Some(乔))}None=>侵(&j,丐(乎,丑),&mut 乄),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丑,丨.侓,丨.享,丨.丝,丨.俯,丨.京,J::from(丨.偀),丨.伵,乎.elapsed());僊(&丨.丆)}Err(仦)=>{eprintln!("plan: cannot read the input: {}"
,仦);"WAIT".to_string()}},)}#[derive(Default)]struct 俓{典:BTreeMap<Z,F>,}struct 众{丌:K<L>,儤:O,乎:O,伵:K<K<L>>,儣:K<(F,C,C)>,倨:C,}impl 众{fn 併(&self,j:&I,一:F)->C{if
self.倨==0{return 0;}let(为,东)=(j.丂(一),j.丂(1-一));let mut 乪=0;for&(q,且,估)in&self.儣{乪+=if 为.三(q){且}else if 东.三(q){-且}else{估};}self.倨*乪/4}}fn 乔(j:&I,丝:&mut
俓)->M<众>{let 亀=j.乂();{return None;}}const 偽:F=8;enum 偙{兵,}struct 僀{一:F,d:[J;P],亖:G,企:G,乺:偙,具:O,下:C,}const 偗:乳=45.0;const 偧:乳=800.0;const 俚:乳=1.0;const
催:乳=0.6;fn 丐(乎:九,丑:Z)->乖{if let Some(予)=关("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乖{乛:None,丳:None,乒:None,予,};}let
侵=if 丑==1{俚.min(10.0)}else{俚};let 伎=(佷()*侵).min(100.0);let 儞=if 丑==1{偧}else{偗};let 丫=Duration::from_secs_f64(儞/1000.0*伎);let 乒=俇.map(|_|{let 伎=佷().min(100.0);乎+Duration::from_secs_f64(偝/1000.0*伎)});乖{乛:Some(乎+丫.mul_f64(催)),丳:Some(乎+丫),乒,予:Q::MAX,}}const
傝:F=9;const 傗:今=今{丙:3,両:1,下:1,丱:2,亖:2,伻:2,丷:6,仱:1,书:0,侍:false,义:傞,};const 傢:Z=0;const 傞:亊=亊::佾{亹:8};const 傜:J=J::MAX;const 備:C=2;const 傼:仡=仡::係;const 傚:C=18;const
傘:C=0;const 傛:F=32;fn 乄()->乾{儩(傛)}fn 儩(亂:F)->乾{let 亥=介::仸{乬:傝,亂,丽:傗,佬:傢,};let 丵=傩.iter().map(|&乡|丰{佭:傜,亽:備,佞:傚,位:傘,..乡}).collect();乾::乃(亥,丵,丰::佋).共(傼)}fn
main(){let 兎=io::stdin();let 兏=io::stdout();if let Err(仦)=儰(&丐,乄(),兎.lock(),兏.lock()){eprintln!("plan: {}",仦);std::process::exit(1);}}const 傽:&str="CG_TIME_SCALE";fn
佷()->乳{儬(关(傽).ok().as_deref())}fn 儬(且:M<&str>)->乳{且.and_then(|亚|亚.trim().parse::<乳>().ok()).filter(|伎|伎.is_finite()&&*伎>0.0).unwrap_or(1.0)}const _:()=assert!(偦==16);const
偦:F=16;const 做:乳=0.4;const 傐:J=4;#[derive(Clone,Copy)]struct 伛{书:G,修:G,伮:G,}impl 伛{fn 伳(j:&I)->伛{let(a,伣)=倢(j,T[0]);let(b,余)=倢(j,T[1]);let 乪=a[T[1]];let
儑=伣[T[1]];let mut 乤=伛{书:G::U,修:G::U,伮:G::U,};for q in j.map().丕.iter(){if 伣[q]==J::MAX||余[q]==J::MAX{continue;}if 伣[q].abs_diff(余[q])<=1{乤.修.丧(q);}if 伣[q].abs_diff(余[q])<=傐{乤.伮.丧(q);}let
儥=伾::from(伣[q])+伾::from(余[q])==伾::from(儑);if 乪>0.0&&儥&&q!=T[0]&&q!=T[1]&&a[q]*b[q]/乪>=做{乤.书.丧(q);}}乤}fn 佥(&self)->G{self.书&self.伮}}fn 兑(j:&I,兊:G)->[J;P]{let
丕=j.map().丕;let mut 万=[J::MAX;P];let mut 亙=兊&丕;let mut 亟=亙;let mut 丟=0u8;while!亟.is_empty(){for q in 亟.iter(){万[q]=丟;}let 丅=(亟.丒()&丕).专(亙);亙|=丅;亟=丅;丟=丟.saturating_add(1);}万}fn
倢(j:&I,丏:F)->([乳;P],[J;P]){let 乘=兑(j,G::q(丏));let mut 义:K<F> =j.map().丕.iter().filter(|&c|乘[c]!=J::MAX).collect();义.sort_by_key(|&c|乘[c]);let mut 丣=[0.0;P];丣[丏]=1.0;for
q in 义{if q==丏{continue;}let 乗=G::q(q).丒()&j.map().丕;丣[q]=乗.iter().filter(|&n|乘[n]!=J::MAX&&乘[n]+1==乘[q]).map(|n|丣[n]).sum();}(丣,乘)}const Y:F=12;const
P:F=Y*Y;const 互:F=4*Y;const 亪:Q=(1<<互)-1;const 佁:Q=1|1<<12|1<<24|1<<36;const 佼:Q=佁<<11;const 俖:Q=(1<<Y)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Q;3]);impl
G{const U:G=G([0;3]);const 偒:G=G([亪;3]);#[inline]fn q(q:F)->G{let mut 也=G::U;也.丧(q);也}#[inline]fn 三(self,q:F)->O{(self.0[q/互]>>(q%互))&1!=0}#[inline]fn
丧(&mut self,q:F){self.0[q/互]|=1<<(q%互);}#[inline]fn clear(&mut self,q:F){self.0[q/互]&=!(1<<(q%互));}#[inline]fn is_empty(self)->O{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
仲(self)->[Q;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 专(self,业:G)->G{G([self.0[0]&!业.0[0],self.0[1]&!业.0[1],self.0[2]&!业.0[2],])}#[inline]fn
iter(self)->佺{佺{侤:self.0,中:0,}}#[inline]fn 佯(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俖)<<(互-Y)),(b>>Y)|((c&俖)<<(互-Y)),c>>Y,])}#[inline]fn 佮(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亪,((b<<Y)&亪)|(a>>(互-Y)),((c<<Y)&亪)|(b>>(互-Y)),])}#[inline]fn
倵(self)->G{let[a,b,c]=self.0;G([(a>>1)&!佼&亪,(b>>1)&!佼&亪,(c>>1)&!佼&亪,])}#[inline]fn 倶(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佁&亪,(b<<1)&!佁&亪,(c<<1)&!佁&亪,])}#[inline]fn
丒(self)->G{let l=self;l.佯()|l.佮()|l.倵()|l.倶()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,业:G)->G{G([self.0[0]&业.0[0],self.0[1]&业.0[1],self.0[2]&业.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,业:G)->G{G([self.0[0]|业.0[0],self.0[1]|业.0[1],self.0[2]|业.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,业:G){*self=*self|业;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::偒.专(self)}}struct 佺{侤:[Q;3],中:F,}impl Iterator for 佺{type Item=F;#[inline]fn
next(&mut self)->M<F>{let l=self;while l.中<3{let 佣=l.侤[l.中];if 佣!=0{l.侤[l.中]=佣&(佣-1);return Some(l.中*互+佣.trailing_zeros()as F);}l.中+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{些{严:Z,x:J,y:J},事{七:J,x:J,y:J},亩{x:J,y:J},云{x:J,y:J},}impl L{fn 兜(&self)->乥{match*self{L::些{严,x,y}=>format!("MOVE {} {x} {y}",严),L::事{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亩{x,y}=>format!("BUILD MINE {x} {y}"),L::云{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
僊(丆:&[L])->乥{if 丆.is_empty(){return "WAIT".to_string();}let mut 乁=乥::with_capacity(16*丆.len());for(丈,世)in 丆.iter().enumerate(){if 丈>0{乁.push(';');}乁.push_str(&世.兜());}乁}#[derive(Clone,Copy,PartialEq,Default)]enum
亓{佌,其,僇,#[default]佻,}impl 亓{fn 亢(self)->J{match self{亓::佌=>1,_=>3,}}fn 低(self)->O{matches!(self,亓::僇|亓::佻)}fn 伝(self)->O{self==亓::佻}}const 五:J=J::MAX;struct
亷{乲:G,丕:G,丩:G,乓:Box<[J]>,丒:[[[J;4];P];2],}thread_local!{static 傃:RefCell<M<Arc<亷>>> =const{RefCell::new(None)};}impl 亷{fn 兆(乲:G,丩:G)->Arc<亷>{傃.with(|什|{let
mut 什=什.borrow_mut();if let Some(伈)=什.as_ref(){if 伈.乲==乲&&伈.丩==丩{return Arc::clone(伈);}}let 伈=Arc::new(亷::佒(乲,丩));*什=Some(Arc::clone(&伈));伈})}fn 佒(乲:G,丩:G)->亷{let
丕=!乲;const 傮:[[(亶,亶);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 丒=[[[五;4];P];2];for(一,个)in 傮.iter().enumerate(){for q in
丕.iter(){let(x,y)=((q%Y)as 亶,(q/Y)as 亶);let mut 丣=0;for&(侖,侗)in 个{let(伱,伲)=(x+侖,y+侗);if(0..Y as 亶).contains(&伱)&&(0..Y as 亶).contains(&伲){let 丅=伲 as F*Y+伱
as F;if 丕.三(丅){丒[一][q][丣]=丅 as J;丣+=1;}}}}}let mut 乓=vec![五;P*P].into_boxed_slice();let mut 侫=[0u8;P];for 丏 in 丕.iter(){let 仙=&mut 乓[丏*P..(丏+1)*P];仙[丏]=0;侫[0]=丏
as J;let(mut 侜,mut 侴)=(0,1);while 侜<侴{let q=侫[侜]as F;侜+=1;for&丅 in&丒[0][q]{if 丅!=五&&仙[丅 as F]==五{仙[丅 as F]=仙[q]+1;侫[侴]=丅;侴+=1;}}}}亷{乲,丕,丩,乓,丒,}}#[inline]fn
乓(&self,丏:F,乜:F)->J{self.乓[丏*P+乜]}}const 傎:Z=100;const 亨:C=15;const 僂:[C;3]=[1,4,20];const T:[F;2]=[0,P-1];#[derive(Clone,Copy,PartialEq)]enum 乞{亅(F),佄,}enum
亃{侅,侄(F),佈(F),}#[derive(Clone)]struct I{map:Arc<亷>,串:亓,不:[G;2],丂:[G;2],为:G,乣:G,丄:[G;2],七:[G;3],亱:G,仝:[Z;P],下:[C;2],両:[C;2],两:F,乂:Z,仔:Z,丛:M<乞>,仩:O,}impl
I{fn 儾(&self,业:&I)->O{let l=self;Arc::ptr_eq(&l.map,&业.map)&&l.串==业.串&&l.不==业.不&&l.丂==业.丂&&l.为==业.为&&l.乣==业.乣&&l.丄==业.丄&&l.七==业.七&&l.亱==业.亱&&l.仝==业.仝&&l.下==业.下&&l.両==业.両&&l.两==业.两&&l.乂==业.乂&&l.仔==业.仔&&l.丛==业.丛}}fn
僾(mut 临:G,不:G)->G{loop{let 丅=(临|临.丒())&不;if 丅==临{return 临;}临=丅;}}fn 儊(儌:G,q:F)->O{const 傧:[(亶,亶);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
仅=Y as 亶;let(x,y)=((q%Y)as 亶,(q/Y)as 亶);let mut 伭=[false;8];for(侩,&(侖,侗))in 伭.iter_mut().zip(傧.iter()){let(伱,伲)=(x+侖,y+侗);*侩=(0..仅).contains(&伱)&&(0..仅).contains(&伲)&&儌.三((伲*仅+伱)as
F);}let Some(乎)=伭.iter().position(|&侩|!侩)else{return true;};let mut 倮=0;let mut 乚=false;let mut 你=false;for 丟 in 1..=8{let 中=(乎+丟)%8;if 伭[中]{if!你{你=true;乚=false;}乚|=中%2==0;}else
if 你{你=false;倮+=F::from(乚);}}倮<=1}fn 倊(临:G,不:G,q:F)->G{let 乗=G::q(q).丒();if!(乗&临).is_empty()&&(乗&不).专(临).is_empty(){临|G::q(q)}else{僾(临,不)}}fn 井(不:G,伃:F)->G{if!不.三(伃){return
G::U;}let mut 临=G::q(伃);loop{let 丅=(临|临.丒())&不;if 丅==临{return 临;}临=丅;}}impl I{fn 两(&self)->F{self.两}fn 乂(&self)->Z{self.乂}fn 丛(&self)->M<乞>{self.丛}fn 串(&self)->亓{self.串}fn
伊(&self,一:F)->C{let l=self;let 丄=l.丄[一];l.下[一]+10*C::from((丄&l.七[0]).count())+20*C::from((丄&l.七[1]).count())+30*C::from((丄&l.七[2]).count())}fn 下(&self,一:F)->C{self.下[一]}fn
両(&self,一:F)->C{self.両[一]}fn 侼(&self,一:F)->F{self.丄[一].count()as F}fn map(&self)->&亷{&self.map}fn 丘(&self,一:F)->G{self.不[一]}fn 丂(&self,一:F)->G{self.丂[一]}fn
丄(&self,一:F)->G{self.丄[一]}fn 仜(&self,q:F)->M<(Z,J)>{let l=self;(l.丄[0]|l.丄[1]).三(q).then(||(l.仝[q],l.侣(q)))}fn 亘(&self)->G{self.丄[self.两]&self.亱}fn 並(&self)->G{self.为}fn
乫(&self)->G{self.乣}fn 入(&self,q:F)->M<J>{(q<P&&(self.丄[0]|self.丄[1]).三(q)).then(||self.侣(q))}fn 亴(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
免(&mut self,一:F){let l=self;if l.仩{debug_assert_eq!(l.丂,[井(l.不[0],T[0]),井(l.不[1],T[1])]);}else{l.丂=[井(l.不[0],T[0]),井(l.不[1],T[1])];l.仩=true;}let 僣=l.丄[一].专(l.丂[一]);l.侮(僣);l.俲();l.下[一]+=l.両[一];if
l.下[一]<0{l.下[一]=0;l.侮(l.丄[一]);}l.亱|=l.丄[一];}fn 俲(&mut self){for 一 in 0..2{self.俱(一);}}fn 俱(&mut self,一:F){let l=self;let 丂=l.丂[一];let 丄=丂&l.丄[一];let mut
両=C::from(丂.count())+4*C::from((丂&l.为).count());for(七,內)in 僂.iter().enumerate(){両-=內*C::from((丄&l.七[七]).count());}l.両[一]=両;}fn 伨(&mut self){let l=self;if
l.丛.is_some(){return;}if l.两==1{if l.乂>=傎{l.丛=Some(match l.伊(0).cmp(&l.伊(1)){侾=>乞::亅(0),便=>乞::亅(1),侽=>乞::佄,});return;}l.乂+=1;}l.两=1-l.两;l.免(l.两);}fn 侪(&mut
self,丆:&[L]){let l=self;if l.丛.is_some(){return;}let 侙=l.仔;for&世 in 丆{if l.僩(世,侙){continue;}l.乏(世);if l.丛.is_some(){return;}}l.伨();}fn 僩(&self,世:L,侙:Z)->O{let
l=self;match 世{L::些{严,x,y}=>{l.任(x,y).is_none()||严>=侙||l.倃(l.两,严).is_none()}L::事{七,x,y}=>{l.任(x,y).is_none()||七==0||七>l.串.亢()}L::亩{x,y}|L::云{x,y}=>{l.任(x,y).is_none()}}}#[inline]fn
任(&self,x:J,y:J)->M<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乲.三(y*Y+x)).then_some(y*Y+x)}fn 倃(&self,一:F,严:Z)->M<F>{self.丄[一].iter().find(|&q|self.仝[q]==严)}#[inline]fn
侣(&self,q:F)->J{if self.七[0].三(q){1}else if self.七[1].三(q){2}else{3}}fn 伟(&self,么:F)->G{let 乫=self.乣&self.不[么];let 丂=self.丂[么];乫|(丂&(丂&乫).丒())}fn 乿(&self,一:F,七:J)->G{let
l=self;debug_assert!((1..=3).contains(&七));let 么=1-一;let 丄=l.丄[0]|l.丄[1];let 伧=l.仏();let 兤=match 七{1 if l.串==亓::佌=>l.七[1]|l.七[2],1=>丄,2=>l.七[1]|l.七[2],_=>G::U,};let
乿=伧|l.不[么].专(兤);if 七<3{乿.专(l.伟(么))}else{乿}}fn 佚(&self,一:F)->[G;3]{let l=self;let 么=1-一;let 丄=l.丄[0]|l.丄[1];let 伧=l.仏();let 东=l.不[么];let 仰=l.七[1]|l.七[2];let
兪=if l.串==亓::佌{仰}else{丄};let 伟=l.伟(么);let 代=[(伧|东.专(兪)).专(伟),(伧|东.专(仰)).专(伟),伧|东,];debug_assert!((1..=3u8).all(|七|代[F::from(七)-1]==l.乿(一,七)));代}fn 体(&self,一:F,七:J,q:F)->O{let
l=self;let 么=1-一;let 倍=l.丄[0].三(q)||l.丄[1].三(q);let 俬=if l.不[么].三(q){let 仰=l.七[1].三(q)||l.七[2].三(q);let 僑=match 七{1 if l.串==亓::佌=>!仰,1=>!倍,2=>!仰,_=>true,};僑&&(七>=3||!l.僕(么,q))}else{l.map.丕.三(q)&&!倍&&!l.为.三(q)&&!l.乣.三(q)&&q!=T[0]&&q!=T[1]};debug_assert_eq!(俬,l.乿(一,七).三(q));俬}fn
僕(&self,么:F,q:F)->O{let l=self;let 企=|中:F|l.乣.三(中)&&l.丂[么].三(中);l.乣.三(q)||(l.丂[么].三(q)&&l.map.丒[0][q].iter().take_while(|&&丅|丅!=五).any(|&丅|企(F::from(丅))))}fn
仪(&self,一:F)->G{self.丂[一]|self.丂[一].丒()}fn 仏(&self)->G{let l=self;let 丄=l.丄[0]|l.丄[1];let 儃=G::q(T[0])|G::q(T[1]);l.map.丕.专(丄|l.为|l.乣|儃)}fn 乏(&mut self,世:L)->O{let
l=self;if l.丛.is_some(){return false;}let 一=l.两;let 从=match 世{L::事{七,x,y}=>l.兟(一,七,x,y),L::些{严,x,y}=>l.儜(一,严,x,y),L::亩{x,y}=>l.佒(一,true,x,y),L::云{x,y}=>l.佒(一,false,x,y),};let
Some(从)=从 else{return false;};match 从{亃::侅=>{}亃::侄(q)if l.仩=>{l.丂[一]=倊(l.丂[一],l.不[一],q);}亃::佈(q)if l.仩=>{l.丂[一]=倊(l.丂[一],l.不[一],q);let 东=l.丂[1-一];l.丂[1-一]=if!东.三(q){东}else
if q!=T[1-一]&&儊(东,q){东.专(G::q(q))}else{井(l.不[1-一],T[1-一])};}亃::侄(_)=>l.丂[一]=井(l.不[一],T[一]),亃::佈(_)=>{l.丂=[井(l.不[0],T[0]),井(l.不[1],T[1])];}}debug_assert!(!l.仩||l.丂==[井(l.不[0],T[0]),井(l.不[1],T[1])]);if
matches!(从,亃::佈(_)){l.俲();}else{l.俱(一);}if!l.不[0].三(T[0]){l.丛=Some(乞::亅(1));}else if!l.不[1].三(T[1]){l.丛=Some(乞::亅(0));}true}fn 侮(&mut self,丙:G){let l=self;l.丄[0]=l.丄[0].专(丙);l.丄[1]=l.丄[1].专(丙);for
七 in&mut l.七{*七=七.专(丙);}l.亱=l.亱.专(丙);}fn 偄(&mut self,一:F,q:F)->亃{let l=self;l.侮(G::q(q));l.为.clear(q);l.乣.clear(q);let 么=1-一;if l.不[么].三(q){l.不[么].clear(q);l.不[一].丧(q);亃::佈(q)}else
if l.不[一].三(q){亃::侅}else{l.不[一].丧(q);亃::侄(q)}}fn 兟(&mut self,一:F,七:J,x:J,y:J)->M<亃>{let l=self;if 七==0||七>l.串.亢(){return None;}let q=l.任(x,y)?;let 上=10*C::from(七);if
l.下[一]<上||!l.仪(一).三(q)||!l.体(一,七,q){return None;}let 从=l.偄(一,q);l.倣(一,七,q,l.仔);l.仔=l.仔.saturating_add(1);l.下[一]-=上;Some(从)}fn 倣(&mut self,一:F,七:J,q:F,严:Z){self.丄[一].丧(q);self.七[F::from(七)-1].丧(q);self.仝[q]=严;}fn
儜(&mut self,一:F,严:Z,x:J,y:J)->M<亃>{let l=self;let 丗=l.任(x,y)?;let 丏=l.倃(一,严)?;if!l.亱.三(丏){return None;}let 七=l.侣(丏);let 乗=l.map.丒[一][丏];if 乗.contains(&(丗
as J))&&!l.体(一,七,丗){return None;}let mut 与=l.map.乓(丏,丗);let mut 伥=None;for&丅 in 乗.iter().take_while(|&&丅|丅!=五){let 丅=F::from(丅);let 乓=l.map.乓(丅,丗);if 乓<与&&l.体(一,七,丅){与=乓;伥=Some(丅);}}let
伥=伥?;let 从=l.偄(一,伥);l.丄[一].clear(丏);l.七[F::from(七)-1].clear(丏);l.亱.clear(丏);l.倣(一,七,伥,严);Some(从)}fn 佒(&mut self,一:F,为:O,x:J,y:J)->M<亃>{let l=self;let 侊=if
为{l.串.低()}else{l.串.伝()};let q=l.任(x,y)?;let 儦=l.map.丩.三(q);if!侊||l.下[一]<亨||儦!=为||!l.不[一].三(q)||!l.仪(一).三(q)||!l.仏().三(q){return None;}if 为{l.为.丧(q);}else{l.乣.丧(q);}l.下[一]-=亨;Some(亃::侅)}}const
傊:C=1000000000;const 侀:C=0;const 傓:C=1;const 傾:C=2;impl I{fn read(伄:&str,丑:&str,串:亓,乂:Z,)->Result<I,乥>{let mut 丩=K::new();let mut 乇=伄.lines();let 丣=侔(&mut
乇,"mine spot count")?;for _ in 0..丣{let[x,y]=仂(伋(&mut 乇,"a mine spot")?,"a mine spot")?;丩.push((佗(x)?,佗(y)?));}俿(乇,"the initial input")?;let mut 乇=丑.lines();let
mut 依=[0i64;4];for(且,乭)in 依.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侨]=仂(伋(&mut 乇,乭)?,乭)?;if 侨.abs()>傊{return Err(format!("{}: {} is out of range",乭,侨));}*且=侨;}let
mut 乲=G::U;let mut 丙=[G::U;2];let mut 丂=[G::U;2];for y in 0..Y{let 仙=伋(&mut 乇,"a map row")?.trim();if 仙.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,仙));}for(x,伸)in
仙.bytes().enumerate(){let q=y*Y+x;match 伸{b'#'=>乲.丧(q),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let 乽=F::from(伸==b'X'||伸==b'x');丙[乽].丧(q);if 伸.is_ascii_uppercase(){丂[乽].丧(q);}}_=>{return
Err(format!("map row {y} has {:?} at {x}",伸 as char))}}}}let 僖=侔(&mut 乇,"building count")?;let mut 二=K::new();for _ in 0..僖{let 仂=仂(伋(&mut 乇,"a building")?,"a building")?;二.push(仂);}let
侼=侔(&mut 乇,"unit count")?;let mut 丄=K::new();for _ in 0..侼{let 仂=仂(伋(&mut 乇,"a unit")?,"a unit")?;丄.push(仂);}俿(乇,"the turn's input")?;let 倞=二.iter().find(|俨|俨[0]==0&&俨[1]==侀).ok_or("the bot's own HQ is not among the buildings")?;let
倐=侏(倞[2],倞[3],乲)?;let 一=T.iter().position(|&伃|伃==倐).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倐))?;let mut 倷=G::U;for(x,y)in 丩{if
乲.三(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}倷.丧(y*Y+x);}let 侈=|乽:F|if 乽==0{一}else{1-一};let mut j=I{map:亷::兆(乲,倷),串,不:[G::U;2],丂:[G::U;2],为:G::U,乣:G::U,丄:[G::U;2],七:[G::U;3],亱:G::U,仝:[0;P],下:[0;2],両:[0;2],两:一,乂,仔:1,丛:None,仩:false,};for
乽 in 0..2{let 交=侈(乽);j.不[交]=丙[乽];j.丂[交]=丂[乽];j.下[交]=依[2*乽];j.両[交]=依[2*乽+1];}let mut 倝=G::U;for[交,亇,x,y]in 二{let 乽=倪(交)?;let q=侏(x,y,乲)?;if!丙[乽].三(q){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 倝.三(q){return Err(format!("two buildings at ({x}, {y})"));}倝.丧(q);match 亇{侀 if q==T[侈(乽)]=>{}侀=>{return
Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}傓=>j.为.丧(q),傾=>j.乣.丧(q),_=>return Err(format!("unknown building type {}",亇)),}}let mut 主=G::U;let
mut 佢=0u32;for[交,严,七,x,y]in 丄{let 乽=倪(交)?;let q=侏(x,y,乲)?;if!丙[乽].三(q){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if 主.三(q){return
Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 严=Z::try_from(严).map_err(|_|format!("unit id {} is out of range",严))?;if
主.iter().any(|业|j.仝[业]==严){return Err(format!("two units have id {}",严));}主.丧(q);j.丄[侈(乽)].丧(q);j.七[七 as F-1].丧(q);j.仝[q]=严;佢=佢.max(严);}if!主.is_empty(){j.仔=佢.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佢))?;}j.亱=j.丄[一];j.仩=j.丂==[井(j.不[0],T[0]),井(j.不[1],T[1])];Ok(j)}}fn
伋<'a>(乇:&mut Lines<'a>,乭:&str)->Result<&'a str,乥>{乇.next().ok_or_else(||format!("the text ends before {}",乭))}fn 俿(mut 乇:Lines<'_>,乭:&str)->Result<(),乥>{match
乇.find(|乁|!乁.trim().is_empty()){Some(乁)=>Err(format!("extra text after the end of {}: {:?}",乭,乁)),None=>Ok(()),}}fn 仂<const N:F>(乁:&str,乭:&str)->Result<[C;N],乥>{let
mut 仲=乁.split_whitespace();let mut 仞=[0i64;N];for 且 in&mut 仞{let 亵=仲.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乭,乁))?;*且=亵.parse().map_err(|_|format!("{}: {:?} is not an integer",乭,亵))?;}if
仲.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乭,乁));}Ok(仞)}fn 侔(乇:&mut Lines<'_>,乭:&str)->Result<F,乥>{let[丣]=仂(伋(乇,乭)?,乭)?;F::try_from(丣).ok().filter(|&丣|丣<=P).ok_or_else(||format!("{}: {} is out of range",乭,丣))}fn
佗(且:C)->Result<F,乥>{F::try_from(且).ok().filter(|&且|且<Y).ok_or_else(||format!("coordinate {} is off the map",且))}fn 侏(x:C,y:C,乲:G)->Result<F,乥>{let q=佗(y)?*Y+佗(x)?;if
乲.三(q){return Err(format!("({x}, {y}) is a void cell"));}Ok(q)}fn 倪(交:C)->Result<F,乥>{match 交{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",交)),}}const
偳:C=15;const 傕:C=6;const 俛:C=10;const 储:J=3;const 傷:O=false;const 偸:C=0;const fn 佟(一:F)->F{if 一==0{1}else{P-2}}const fn 侹(乼:O,q:F)->F{if 乼{P-1-q}else{q}}fn
兙(乼:O,丙:G)->K<F>{let mut 万:K<F> =丙.iter().collect();if 乼{万.reverse();}万}#[derive(Clone,Copy)]struct 丰{举:C,佖:C,俵:J,侟:C,佞:C,倘:C,佭:J,俴:C,俳:C,位:C,伀:C,伐:C,乍:C,伅:C,仛:C,亽:C,佳:O,佦:O,佟:C,}impl
丰{const fn 乼(&self,一:F)->O{if 一==1{self.佳}else{self.佦}}const 佋:丰=丰{举:3,佖:2,俵:12,侟:4,佞:偳,倘:傕,佭:储,俴:2,俳:2,位:0,伀:0,伐:0,乍:0,伅:0,仛:0,亽:0,佳:傷,佦:false,佟:偸,};const
fn 兰(self,伀:C,伐:C,乍:C)->丰{丰{伀,伐,乍,..self}}const fn 兯(self,伅:C,仛:C)->丰{丰{伅,仛,..self}}}fn 伽(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 乯(j:&I,丏:G)->[J;P]{let mut
乘=[J::MAX;P];let 丕=j.map().丕;let mut 习=丏&丕;let mut 主=习;let mut d=0u8;while!习.is_empty(){for q in 习.iter(){乘[q]=d;}let 丅=(习.丒()&丕).专(主);主|=丅;习=丅;d=d.saturating_add(1);}乘}fn
僸(j:&I)->J{let 乘=乯(j,j.丘(0));j.丘(1).iter().map(|q|乘[q]).min().unwrap_or(J::MAX)}struct 仌<'a>{乡:&'a 丰,丁:F,东:[J;P],休:[J;P],丼:G,乚:G,丯:G,丩:G,丄:G,}impl 仌<'_>{fn
乃<'a>(j:&I,乡:&'a 丰)->仌<'a>{let 丁=j.两();let 为=乯(j,j.丘(丁));let 东=乯(j,j.丘(1-丁));let 休=乯(j,G::q(T[1-丁]));let 丼=j.map().丕.专(j.丘(0)|j.丘(1));let mut 乚=G::U;for
q in 丼.iter(){if 为[q]<=东[q]{乚.丧(q);}}仌{乡,丁,东,休,丼,乚,丯:j.丘(丁),丩:j.map().丩,丄:j.丄(丁),}}fn 且(&self,q:F)->C{let l=self;let p=l.乡;let 举=C::from((G::q(q).丒()&l.丼).count());let
亹=p.俵;let 佖=C::from(亹)-C::from(l.东[q].min(亹));let 伃=if p.侟>0{C::from(l.休[q].min(30))/p.侟}else{0};let 不=C::from((G::q(q).丒()&l.丯).count());let 乁=if 不<=1{p.伐}else{0};let
乍=if l.丩.三(q){p.乍}else{0};let 乍=if q==佟(l.丁)&&l.丩.三(q){乍+p.佟}else{乍};let 佲=if 举==0{p.伅}else{0};let 仛=p.仛*(22-C::from(l.休[q].min(22)));let 亽=p.亽*C::from((G::q(q).丒()&l.丄).count());p.举*举+p.佖*佖-伃+p.伀*不-乁+乍-佲+仛-亽}fn
与(&self,丙:G)->M<F>{let 兕=self.乡.乼(self.丁);丙.iter().max_by_key(|&q|(self.且(q),伖(侹(兕,q))))}fn 侒(&mut self,q:F){let l=self;l.丼.clear(q);l.乚.clear(q);l.丯.丧(q);l.丄.丧(q);}}fn
伶(j:&mut I,世:L,万:&mut Vec<L>)->O{let 保=j.乏(世);if 保{万.push(世);}保}fn 丟(j:&mut I,丏:F,乜:F,万:&mut Vec<L>)->O{let Some((严,_))=j.仜(丏)else{return false;};let(x,y)=伽(乜);伶(j,L::些{严,x,y},万)}fn
兦(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-俛}#[derive(Clone,Copy)]enum 乸{伙,仈{並:J,丄:J},}fn 侺(j:&I,乡:&丰,仍:乸)->K<L>{let mut 乙=j.clone();let
mut 丑=仌::乃(j,乡);let mut 万=K::new();亣(&mut 乙,&mut 丑,&mut 万);match 仍{乸::伙=>儳(&mut 乙,&mut 丑,&mut 万),乸::仈{並,丄}=>{僳(&mut 乙,&mut 丑,並,丄,&mut 万)}}万}fn 亣(j:&mut
I,丑:&mut 仌<'_>,万:&mut Vec<L>){let 丁=丑.丁;let mut 亿:K<F> =K::new();loop{let 乀=j.乿(丁,1);let mut 们:M<(Z,F)> =None;for 丏 in 兙(丑.乡.乼(丁),j.亘()){if 亿.contains(&丏){continue;}let
仃=(G::q(丏).丒()&丑.丼&乀).count();if 仃==0{亿.push(丏);}else if 们.is_none_or(|(n,_)|仃<n){们=Some((仃,丏));}}let Some((_,丏))=们 else{break;};丑.丄.clear(丏);match 丑.与(G::q(丏).丒()&丑.丼&乀){Some(乜)if
丟(j,丏,乜,万)=>丑.侒(乜),_=>{丑.丄.丧(丏);亿.push(丏);}}}for 丏 in 亿{if!j.亘().三(丏){continue;}let 丗=[丑.乚,丑.丼].into_iter().find_map(|丙|{丙.iter().min_by_key(|&q|{(j.map().乓(丏,q),侹(丑.乡.乼(丁),q),)})});if
let Some(丗)=丗{丟(j,丏,丗,万);}}}fn 儳(j:&mut I,丑:&mut 仌<'_>,万:&mut Vec<L>){let 丁=丑.丁;let p=丑.乡;let h=(p.佞-C::from(j.乂())).max(p.倘);let 党=(C::from(僸(j))-p.俴).max(0)/p.俳.max(1)+p.位;loop{let
下=j.下(丁);let 丄=j.侼(丁)as C;let 仯=C::from(丑.乚.count());let q=丑.与(j.仪(丁)&丑.丼&j.乿(丁,1));let 偊=兦(h,(仯/(丄+1)).min(党));let 俭=q.is_some()&&下>=俛&&偊>0;let 候=4*h-亨;let
乍=倚(j,丑);let 僛=乍.is_some()&&下>=亨&&候>0;if 僛&&(!俭||候>=偊){let(x,y)=伽(乍.unwrap_or_default());if 伶(j,L::亩{x,y},万){continue;}break;}let Some(q)=q.filter(|_|俭)else{break;};let(x,y)=伽(q);if!伶(j,L::事{七:1,x,y},万){break;}丑.侒(q);}}fn
倚(j:&I,丑:&仌<'_>)->M<F>{let 丁=丑.丁;(j.map().丩&j.丂(丁)&j.仏()).iter().filter(|&乍|丑.东[乍]>丑.乡.佭).min_by_key(|&乍|{(j.map().乓(T[丁],乍),侹(丑.乡.乼(丁),乍),)})}fn 僳(j:&mut
I,丑:&mut 仌<'_>,並:J,丄:J,万:&mut Vec<L>,){let 丁=丑.丁;for _ in 0..並{let Some(乍)=倚(j,丑)else{break;};let(x,y)=伽(乍);if!伶(j,L::亩{x,y},万){break;}}for _ in 0..丄{let
Some(q)=丑.与(j.仪(丁)&丑.丼&j.乿(丁,1))else{break;};let(x,y)=伽(q);if!伶(j,L::事{七:1,x,y},万){break;}丑.侒(q);}}fn 亙(j:&I)->O{if j.丛().is_some(){return false;}let 丁=j.两();let
下=j.下(丁);let 丷=件::乃(j,丁,true);j.丘(1-丁).iter().any(|q|丷.上[q]<=下)}#[derive(Clone,Copy)]struct 久{亏:J,仍:乸,}const 俀:J=J::MAX;const 偘:[乸;8]=[乸::伙,乸::仈{並:0,丄:0},乸::仈{並:0,丄:1},乸::仈{並:0,丄:2},乸::仈{並:0,丄:俀,},乸::仈{並:1,丄:0},乸::仈{並:1,丄:1},乸::仈{並:1,丄:俀,},];struct
俆<'a>{丵:&'a[丰],伯:丰,乩:久,亾:M<九>,兂:会,}impl 俆<'_>{fn 乡(&self,丟:久)->&丰{&self.丵[F::from(丟.亏)%self.丵.len()]}fn 丆(&self,j:&I,丟:久)->K<L>{侺(j,self.乡(丟),丟.仍)}}fn
侰(j:&I,丁:F)->Q{let mut hash:Q=0xcbf29ce484222325;let mut 侥=|亵:Q|hash=(hash^亵).wrapping_mul(0x0100000001b3);for(兖,也)in[j.丘(丁),j.丄(丁),j.並()].into_iter().enumerate(){for
q in 也.iter(){侥(((兖 as Q)<<8)|q as Q);}侥(0xff);}侥(j.下(丁)as Q);hash}enum 介{仸{乬:F,亂:F,丽:今,佬:Z,},}enum 仡{俔,係,}struct 乾{亥:介,丵:K<丰>,伯:丰,丌:K<久>,作:K<Q>,伍:F,丢:Z,伺:仡,仕:O,}impl
乾{fn 乃(亥:介,丵:K<丰>,伯:丰)->乾{乾{亥,丵,伯,丌:K::new(),作:K::new(),伍:0,丢:0,伺:仡::俔,仕:false,}}fn 共(mut self,伺:仡)->乾{self.伺=伺;self}fn 儱(&mut self,j:&I)->O{let l=self;let
先=matches!(l.亥,介::仸{..});let 儲=!先&&l.丢>0&&l.伍>=l.作.len();if!l.仕&&(儲||亙(j)){l.仕=true;}!l.仕}fn 丞(&mut self){self.仕=true;}fn 丑(&mut self,j:&I,亾:M<九>)->K<L>{let
l=self;if l.丢==0&&matches!(l.亥,介::仸{..}){let 丁=j.两();let 僋=match l.伺{仡::俔=>false,仡::係=>丁==1,};if 僋{let 乼=儛(j,丁);for 乡 in l.丵.iter_mut(){if 丁==1{乡.佳=乼;}else{乡.佦=乼;}}}}let
俺=俆{丵:&l.丵,伯:l.伯,乩:久{亏:0,仍:乸::伙,},亾,兂:会::偞,};let 丁=j.两();let 儧=l.作.get(l.伍)==Some(&侰(j,丁));let 僲=matches!(l.亥,介::仸{佬,..}if 佬>0&&j.乂()>=佬);if!儧||僲{let first=l.丢==0;l.丌=match
l.亥{介::仸{乬,亂,丽,..}=>{let 丽=&丽;let 乩=傦;let mut 个=丌(j,&l.丵,乩,乬,亂,亾,丽,);个.resize(乬,乩);个}};l.作=match l.亥{介::仸{..}=>光(j,&l.丵,&l.丌),};l.伍=0;l.丢+=1;}let 丟=l.丌.get(l.伍).copied().unwrap_or(俺.乩);l.伍+=1;俺.丆(j,丟)}}fn
光(j:&I,丵:&[丰],丌:&[久])->K<Q>{let 丁=j.两();let mut 倓=K::with_capacity(丌.len());let mut 亦=j.clone();for&丟 in 丌{if 亦.丛().is_some(){break;}倓.push(侰(&亦,丁));亦=侉(&亦,&丆(&亦,丵,丟));}倓}const
傿:C=3;struct 会{乬:C,}impl 会{const 偞:会=会{乬:傿};}fn 个(j:&I,丏:G)->[J;P]{let 丕=j.map().丕;let mut 乘=[J::MAX;P];let mut 习=丏&丕;let mut 主=习;let mut d=0u8;while!习.is_empty(){for
q in 习.iter(){乘[q]=d;}let 丅=(习.丒()&丕).专(主);主|=丅;习=丅;d=d.saturating_add(1);}乘}fn 兩(j:&I,一:F)->C{let 丯=个(j,j.丂(一));let 东=个(j,j.丂(1-一));j.map().丕.iter().map(|q|match
丯[q].cmp(&东[q]){_ if 丯[q]==J::MAX=>0,便=>2,侽=>1,侾=>0,}).sum()}const 傩:[丰;27]=丵();const 傦:久=久{亏:16,仍:乸::伙,};const fn 丵()->[丰;27]{let 伀=[0,2,4];let 伐=[0,3,6];let
仛=[0,1,2];let mut 万=[丰::佋;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 伅=if g>0||t>0{4}else{0};万[i]=丰::佋.兰(伀[g],伐[t],0).兯(伅,仛[w]);i+=1;}万}#[derive(Default)]struct
來{丙:C,両:C,下:C,亖:C,丱:C,伻:C,丷:C,仱:C,}#[derive(Clone,Copy)]struct 今{丙:C,両:C,下:C,丱:C,亖:C,伻:C,丷:C,仱:C,书:C,侍:O,义:亊,}#[derive(Clone,Copy,PartialEq)]enum 亊{俏,俅(佽),佾{亹:C},仠(仠),俁,}fn
兛(j:&I,一:F)->[J;P]{let 丯=乯(j,G::q(T[一]));let 东=乯(j,G::q(T[1-一]));let mut 亞=G::U;let mut 乚=G::U;for c in j.map().丕.iter(){if 丯[c]==J::MAX||东[c]==J::MAX{continue;}if
丯[c]==东[c]{亞.丧(c);}if 丯[c]<=东[c]{乚.丧(c);}}let d=乯(j,亞);let mut 万=[J::MAX;P];for c in 乚.iter(){万[c]=d[c];}万}fn 僒(j:&I,一:F,亞:&[J;P])->C{let d=乯(j,j.丂(一));(0..P).filter(|&c|亞[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亞[c]){便=>2,侽=>1,侾=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仠{傠,}impl 仠{fn 伒(self,a:C,b:C,d:C)->C{let 仭=(a-b).abs()/2;match self{仠::傠=>a.min(d/2),}}}fn
僶(j:&I,一:F,侘:仠)->[C;P]{let 丯=乯(j,G::q(T[一]));let 东=乯(j,G::q(T[1-一]));let d=C::from(丯[T[1-一]]);let mut 万=[0;P];for c in 0..P{if 丯[c]!=J::MAX&&东[c]!=J::MAX{万[c]=侘.伒(C::from(丯[c]),C::from(东[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
佽{傸(C),}impl 佽{fn 伒(self,仭:C)->C{match self{佽::傸(乷)=>(乷-仭).max(0).pow(2),}}}type 但=[C;4];fn 元(j:&I,一:F)->[C;P]{struct 俈{丂:G,伦:[伾;P],仓:[伾;P],仅:[C;P],丱:[C;P],佶:伾,}fn
佸(d:&mut 俈,v:F){d.佶+=1;d.伦[v]=d.佶;d.仓[v]=d.佶;d.仅[v]=1;for w in(G::q(v).丒()&d.丂).iter(){if d.伦[w]==0{佸(d,w);d.仅[v]+=d.仅[w];d.仓[v]=d.仓[v].min(d.仓[w]);if
d.仓[w]>=d.伦[v]{d.丱[v]+=d.仅[w];}}else{d.仓[v]=d.仓[v].min(d.伦[w]);}}}let mut d=俈{丂:j.丂(一),伦:[0;P],仓:[0;P],仅:[0;P],丱:[0;P],佶:0,};let 买=T[一];if d.丂.三(买){佸(&mut
d,买);}d.丱[买]=0;d.丱}fn 充(j:&I,一:F)->來{let 丂=j.丂(一);let 丱=元(j,一);let 休=乯(j,G::q(T[1-一]));let mut 万=來{丙:C::from(丂.count()),両:j.両(一),下:j.下(一),丷:C::MAX,仱:兩(j,一)/2,..來::default()};for
q in 丂.iter(){if 丱[q]>0{万.亖+=1;万.丱=万.丱.max(丱[q]);}if q!=T[一]&&(G::q(q).丒()&丂).count()<=1{万.伻+=1;}万.丷=万.丷.min(C::from(休[q]));}万}fn 全(j:&I,一:F,丽:&今,伮:G)->C{let
伭=C::from((j.丘(一)&伮).count());let s=充(j,一);let o=丽;o.丙*s.丙+o.両*s.両+o.下*s.下-o.丱*s.丱-o.亖*s.亖-o.伻*s.伻-o.丷*s.丷.min(30)+o.仱*s.仱+o.书*伭}fn 佥(j:&I)->G{伛::伳(j).佥()}fn
儘(j:&I)->G{let 丯=乯(j,G::q(T[0]));let 东=乯(j,G::q(T[1]));let mut 乺=G::U;for c in j.map().丕.iter(){if 丯[c]!=J::MAX&&东[c]!=J::MAX&&丯[c].abs_diff(东[c])<=2{乺.丧(c);}}乺}fn
仮(j:&I)->[C;P]{let a=乯(j,G::q(T[0]));let b=乯(j,G::q(T[1]));let mut 万=[C::MAX;P];for c in 0..P{if a[c]!=J::MAX&&b[c]!=J::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
仺{书:G,乺:G,亏:[C;P],仮:[C;P],习:G,亞:[J;P],}impl 仺{fn 伳(j:&I,丽:&今)->仺{let 倕=matches!(丽.义,亊::俏);let mut 亏=[0;P];if let 亊::俅(僥)=丽.义{for(w,仭)in 亏.iter_mut().zip(仮(j)){*w=if
仭==C::MAX{0}else{僥.伒(仭)};}}if let 亊::仠(侘)=丽.义{亏=僶(j,j.两(),侘);}let(儺,习)=match 丽.义{亊::佾{..}=>{let r=仮(j);let mut f=G::U;for(c,&仭)in r.iter().enumerate(){if
仭==0{f.丧(c);}}(r,f)}_=>([C::MAX;P],G::U),};仺{亏,仮:儺,习,亞:if 丽.义==亊::俁{兛(j,j.两())}else{[J::MAX;P]},书:if 丽.书!=0||倕{伛::伳(j).佥()}else{G::U},乺:if 倕{儘(j)}else{G::U},}}}fn
伆(j:&I,一:F,丽:&今,乤:仺)->但{let 伏=全(j,一,丽,乤.书);match 丽.义{亊::俅(_)|亊::仠(_)=>{let 丂=j.丂(一);let 六:C=丂.iter().map(|c|乤.亏[c]).sum();[C::from(丂.count()),六,伏,0]}亊::佾{亹}=>{let
丂=j.丂(一);let d=乯(j,丂);let 僵:C=乤.习.iter().map(|c|C::from(d[c]).min(亹)).sum();[C::from(丂.count()),-僵,伏,0]}亊::俁=>[C::from(j.丂(一).count()),僒(j,一,&乤.亞),伏,0,],亊::俏=>{let
丘=j.丘(一);let 书=C::from((丘&乤.书).count());let 乺=C::from((丘&乤.乺).count());match 丽.义{_=>[C::from(j.丂(一).count()),书,乺,伏],}}}}fn 侉(j:&I,丆:&[L])->I{let mut 丅=j.clone();丅.侪(丆);if
丅.丛().is_none(){丅.侪(&[]);}丅}fn 丆(j:&I,丵:&[丰],丟:久)->K<L>{侺(j,&丵[F::from(丟.亏)%丵.len()],丟.仍,)}fn 値(j:&I,丵:&[丰],丌:&[久],乩:久,乬:F,)->I{let mut 亦=j.clone();for
丑 in 0..乬{if 亦.丛().is_some(){break;}let 丟=丌.get(丑).copied().unwrap_or(乩);亦=侉(&亦,&丆(&亦,丵,丟));}亦}fn 児(j:&I,丵:&[丰],侍:O)->K<(久,K<L>)>{let mut 万:K<(久,K<L>)>
=K::new();for 亏 in 0..丵.len().min(F::from(J::MAX)){for&仍 in&偘{let 丟=久{亏:亏 as J,仍,};let c=丆(j,丵,丟);if!万.iter().any(|(_,业)|*业==c){万.push((丟,c));}}}万}fn 僐(j:&I,丵:&[丰],乩:久,乬:F,亂:F,亾:M<九>,丽:&今,)->K<久>{let
丁=j.两();let 伴=||亾.is_some_and(|t|九::now()>=t);let 乤=仺::伳(j,丽);let 亳=|丌:&[久]|伆(&値(j,丵,丌,乩,乬),丁,丽,乤);let mut 与:(但,K<久>)=(亳(&[]),K::new());let mut 习:K<(I,K<久>)>
=vec![(j.clone(),K::new())];for 僨 in 0..乬{let mut 人:K<(但,I,K<久>)> =K::new();let mut 主:HashMap<Q,F> =HashMap::new();for(倜,丌)in&习{if 伴(){break;}for(丟,c)in
児(倜,丵,丽.侍){let 丅=侉(倜,&c);let mut 侑=丌.clone();侑.push(丟);let v=伆(&丅,丁,丽,乤);let 伆=侰(&丅,丁);match 主.get(&伆){Some(&中)if 人[中].0>=v=>{}Some(&中)=>人[中]=(v,丅,侑),None=>{主.insert(伆,人.len());人.push((v,丅,侑));}}}}if
人.is_empty(){break;}人.sort_by(|a,b|b.0 .cmp(&a.0));人.truncate(亂);let 什=僨+1==乬||伴();for(i,(_,_,丌))in 人.iter().take(if 什{亂}else{1}).enumerate(){if i>0&&伴(){break;}let
v=亳(丌);if v>与.0{与=(v,丌.clone());}}if 什{break;}习=人.into_iter().map(|(_,s,p)|(s,p)).collect();}与.1}fn 丌(j:&I,丵:&[丰],乩:久,乬:F,儖:F,亾:M<九>,丽:&今,)->K<久>{let 丁=j.两();let
乤=仺::伳(j,丽);let 亳=|丌:&[久]|伆(&値(j,丵,丌,乩,乬),丁,丽,乤);let mut 与:(但,K<久>)=(亳(&[]),K::new());let mut 亂=2;loop{let 丶=僐(j,丵,乩,乬,亂,亾,丽);let v=亳(&丶);if v>与.0{与=(v,丶);}let
伴=亾.is_some_and(|t|九::now()>=t);if 伴||(亾.is_none()&&亂>=儖){break;}亂*=2;}与.1}const 傰:Z=7;fn 借(一:F,乼:O)->丰{丰{佭:J::MAX,亽:2,佞:18,位:0,佳:乼&&一==1,佦:乼&&一==0,..丰::佋}}fn
倭(j:&I,丁:F,乼:O)->C{let mut j=j.clone();let 为=借(丁,乼);let 东=借(1-丁,false);loop{if j.丛().is_some()||j.乂()>=傰||亙(&j){break;}let 乡=if j.两()==丁{&为}else{&东};let
丆=侺(&j,乡,乸::伙);j.侪(&丆);}let 丯=乯(&j,j.丂(丁));let 业=乯(&j,j.丂(1-丁));let mut 仫=0;for c in j.map().丕.iter(){match 丯[c].cmp(&业[c]){便=>仫+=1,侾=>仫-=1,侽=>{}}}仫}fn
儛(j:&I,丁:F)->O{倭(j,丁,true)>=倭(j,丁,false)}const 偲:F=4+12;fn 乬(侠:impl BufRead,mut 佨:impl Write,mut 例:impl FnMut(&str,&str,Z,九)->乥,)->Result<(),乥>{let mut
乇=俐{倩:侠};let Some(first)=乇.乁()?else{return Ok(());};let mut 伄=format!("{first}\n");乇.take(丣(&first,"mine spot count")?,&mut 伄)?;let mut 丑=0;loop{let Some(first)=乇.乁()?else{return
Ok(());};let 乎=九::now();丑+=1;let mut 亚=format!("{first}\n");乇.take(偲-1,&mut 亚)?;for 乭 in["building count","unit count"]{let 乁=乇.倫()?;let n=丣(&乁,乭)?;亚.push_str(&乁);亚.push('\n');乇.take(n,&mut
亚)?;}let 例=例(&伄,&亚,丑,乎);writeln!(佨,"{}",例).and_then(|()|佨.flush()).map_err(|仦|format!("turn {}: cannot write the answer: {}",丑,仦))?;}}struct 俐<R>{倩:R,}impl<R:BufRead>俐<R>{fn
乁(&mut self)->Result<M<乥>,乥>{let mut 乁=乥::new();match self.倩.read_line(&mut 乁){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(乁.trim_end_matches(['\r','\n']).to_string())),Err(仦)=>Err(format!("cannot read input: {}",仦)),}}fn
倫(&mut self)->Result<乥,乥>{self.乁()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亚:&mut String)->Result<(),乥>{for
_ in 0..n{亚.push_str(&self.倫()?);亚.push('\n');}Ok(())}}fn 丣(乁:&str,乭:&str)->Result<F,乥>{match 乁.trim().parse::<F>(){Ok(n)if n<=傉=>Ok(n),_=>Err(format!("bad {} {:?}",乭,乁)),}}const
傉:F=144;const 傺:C=3;const 偻:C=2;const 傍:F=16;fn 儯(j:&I,万:&mut Vec<L>){let 一=j.两();let mut 亥=俕{s:j.clone(),一,乊:1-一,丗:T[1-一],佝:T[一],丑:j.乂(),万,};亥.伷();}struct
俕<'a>{s:I,一:F,乊:F,丗:F,佝:F,丑:Z,万:&'a mut Vec<L>,}fn 佹(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 侦(严:Z,q:F)->L{let(x,y)=佹(q);L::些{严,x,y}}fn 偈(七:J,q:F)->L{let(x,y)=佹(q);L::事{七,x,y}}impl
俕<'_>{fn 伷(&mut self){let l=self;if l.仒(){return;}l.亣();if l.仒(){return;}l.二();l.兡();}fn 乘(&self,丏:F,乜:F)->C{C::from(self.s.map().乓(丏,乜))}fn 乏(&mut self,世:L)->O{let
乵=self.s.乏(世);if 乵{self.万.push(世);}乵}fn 伓(&self,丹:&I)->O{丹.丛()==Some(乞::亅(self.一))}fn 仒(&mut self)->O{let l=self;if l.s.丛().is_some(){return false;}for
q in l.s.亘().iter(){if l.乘(q,l.丗)!=1{continue;}let Some((严,_))=l.s.仜(q)else{continue;};let 世=侦(严,l.丗);let mut 丹=l.s.clone();if 丹.乏(世)&&l.伓(&丹){return l.乏(世);}}let
Some(乑)=l.僜()else{return false;};let mut 丹=l.s.clone();if!乑.iter().all(|&世|丹.乏(世))||!l.伓(&丹){return false;}for 世 in 乑{l.乏(世);}true}fn 僜(&self)->M<K<L>>{if
self.儫(){debug_assert!(self.倲().is_none());return None;}self.倲()}fn 儫(&self)->O{let l=self;let 下=l.s.下(l.一);let mut 丮=l.s.丂(l.一);let mut 个=0;while!丮.三(l.丗){个+=1;let
個=丮|丮.丒();if 10*个>下||個==丮{return true;}丮=個;}false}fn 倲(&self)->M<K<L>>{let l=self;const 俋:C=C::MAX;let 乻=l.s.串().亢();let 乀:K<G> =(1..=乻).map(|七|l.s.乿(l.一,七)).collect();let
伪=|q:F|{乀.iter().position(|也|也.三(q)).map(|丈|(丈 as J+1,10*(丈 as C+1)))};let 丂=l.s.丂(l.一);let mut 上=[俋;P];let mut 乐=[F::MAX;P];let mut 乵=[false;P];for q
in 丂.iter(){上[q]=0;}loop{let mut 丅:M<F> =None;for q in 0..P{if!乵[q]&&上[q]<俋&&丅.is_none_or(|n|上[q]<上[n]){丅=Some(q);}}let Some(q)=丅 else{break;};if 上[q]>l.s.下(l.一){break;}乵[q]=true;if
q==l.丗{break;}for&乗 in&l.s.map().丒[0][q]{if 乗==五{break;}let 乗=F::from(乗);if 乵[乗]||丂.三(乗){continue;}let Some((_,他))=伪(乗)else{continue;};if 上[q]+他<上[乗]{上[乗]=上[q]+他;乐[乗]=q;}}}if
上[l.丗]>l.s.下(l.一){return None;}let mut 乑=K::new();let mut q=l.丗;while!丂.三(q){let(七,_)=伪(q)?;乑.push(偈(七,q));q=乐[q];}乑.reverse();Some(乑)}fn 亮(&self,丬:&I)->C{let(丁,仚)=(self.一,self.乊);let
乐=&self.s;let 丣=|也:G|C::from(也.count());let 不=丣(丬.丘(丁))-丣(乐.丘(丁));let 佴=丣(乐.丘(仚))-丣(丬.丘(仚));let 儓=丣(乐.丂(仚))-丣(丬.丂(仚));let 佡=乐.伊(仚)-丬.伊(仚);let 並=丣(乐.並()&乐.丘(仚))-丣(丬.並()&丬.丘(仚));12*不+20*佴+8*(儓-佴).max(0)+5*佡+25*並}fn
倸(&self,q:F)->C{let l=self;let 乍=l.s.map().丩.三(q);if 乍&&l.s.串().低()&&!l.s.丘(l.一).三(q){20}else{0}}fn 倀(&self,丐:C)->O{let l=self;l.s.丄(l.乊).iter().any(|q|l.乘(q,l.佝)<=丐)}fn
亣(&mut self){let l=self;let mut 丄:K<(C,F)> =l.s.亘().iter().map(|q|(l.乘(q,l.丗),q)).collect();丄.sort_unstable();for(仑,q)in 丄{if l.s.丛().is_some(){return;}let
Some((严,七))=l.s.仜(q)else{continue;};let 乀=l.s.乿(l.一,七);let 乗=l.s.map().丒[l.一][q];let mut 与:M<(C,F)> =None;for&丅 in 乗.iter().take_while(|&&丅|丅!=五){let 丅=F::from(丅);if!乀.三(丅){continue;}let
mut 丹=l.s.clone();if!丹.乏(侦(严,丅)){continue;}let 且=if l.伓(&丹){100000}else{l.亮(&丹)+10*(仑-l.乘(丅,l.丗))+l.倸(丅)};if 与.is_none_or(|(乷,_)|且>乷){与=Some((且,丅));}}if
let Some((且,丅))=与{if 且>0{l.乏(侦(严,丅));}}}}fn 二(&mut self){let l=self;if l.s.丛().is_some(){return;}if l.倀(傺){l.兝();}else{l.並();}}fn 兝(&mut self){let l=self;if!l.s.串().伝()||l.s.下(l.一)<亨{return;}let
乗=l.s.map().丒[l.一][l.佝];let 丙:K<F> =乗.iter().take_while(|&&q|q!=五).map(|&q|F::from(q)).collect();let 为=l.s.丘(l.一);if 丙.iter().any(|&q|为.三(q)&&l.s.乫().三(q)){return;}for
q in 丙{let(x,y)=佹(q);if l.乏(L::云{x,y}){return;}}}fn 並(&mut self){let l=self;if!l.s.串().低(){return;}while l.s.下(l.一)>=亨{let 丼=l.s.map().丩&l.s.丘(l.一)&l.s.丂(l.一)&l.s.仏();let
Some(q)=丼.iter().min_by_key(|&q|(l.乘(q,l.佝),q))else{return;};let(x,y)=佹(q);if!l.乏(L::亩{x,y}){return;}}}fn 兡(&mut self){let l=self;let 倬=if l.丑<=3{0}else{5};for
_ in 0..傍{if l.s.丛().is_some(){return;}let 下=l.s.下(l.一);if 下<10{return;}let 儆=l.倀(偻);let 丮=l.s.仪(l.一);let mut 与:M<(C,L)> =None;let mut 侲:M<(C,L)> =None;let
mut 俥=G::U;for 七 in 1..=l.s.串().亢(){let 乀=l.s.乿(l.一,七);let 仃=(丮&乀).专(俥);俥=乀;let 他=10*C::from(七);if 他>下{continue;}for q in 仃.iter(){let 世=偈(七,q);let mut
丹=l.s.clone();if!丹.乏(世){continue;}let 之=丹.下(l.一);let 両=丹.両(l.一);let 佡=l.s.伊(l.乊)-丹.伊(l.乊);let 僈=if 佡>0&&儆{之+両>=0}else{両>=0&&(之>=倬||佡>0)};if!僈{continue;}let
亮=l.亮(&丹);let 且=亮+l.倸(q)-6*l.乘(q,l.丗)-10*(C::from(七)-1);if 亮>0{if 与.is_none_or(|(乷,_)|且>乷){与=Some((且,世));}}else if 両>=3&&之>=倬+10&&七==1{if 侲.is_none_or(|(乷,_)|且>乷){侲=Some((且,世));}}}}let
Some((_,世))=与.or(侲)else{return;};if!l.乏(世){return;}}}}fn 僽(j:&I,万:&mut Vec<L>){万.clear();儯(j,万);}const 乴:C=C::MAX;const 傌:F=8;struct 件{上:[C;P],乐:[J;P],}fn
佘(j:&I,一:F,亣:O,丗:F)->C{俶(j,一,争(j,一,亣),丗)}fn 俶(j:&I,一:F,争:G,丗:F)->C{let mut 上=乴;伬(j,一,争,|丟,乃|{if 乃.三(丗){上=10*丟 as C;}上!=乴});上}fn 俷(j:&I,一:F,争:G,丗:F,丐:C,)->C{let
mut 上=乴;伬(j,一,争,|丟,乃|{if 10*丟 as C>丐{return true;}if 乃.三(丗){上=10*丟 as C;}上!=乴});上}fn 儴(j:&I,一:F,争:G,丫:C,丗:F,丐:C,)->(G,C){let mut 亙=G::U;let mut 上=乴;伬(j,一,争,|丟,乃|{let
中=10*丟 as C;if 中>丫&&(中>丐||上!=乴){return true;}if 中<=丫{亙|=乃;}if 中<=丐&&上==乴&&乃.三(丗){上=中;}上!=乴&&中+10>丫});(亙.专(j.丂(一)),上)}fn 僝(j:&I,一:F,亣:O,丗:F,丐:C,)->C{俷(j,一,争(j,一,亣),丗,丐)}fn
儵(j:&I,一:F,争:G,丫:C)->G{let mut 亙=G::U;伬(j,一,争,|丟,乃|{if 10*丟 as C>丫{return true;}亙|=乃;false});亙.专(j.丂(一))}fn 僟(j:&I,一:F,争:G)->[C;P]{let mut 以=[乴;P];伬(j,一,争,|丟,乃|{for
q in 乃.iter(){以[q]=10*丟 as C;}false});以}fn 争(j:&I,一:F,亣:O)->G{if 亣&&一==j.两(){j.亘()}else{G::U}}fn 伬(j:&I,一:F,争:G,mut 佸:impl FnMut(F,G)->O,){let 乻=j.串().亢();let
mut 伪=[G::U;3];let mut 乿=[G::U;3];let mut 主=G::U;let 伢=j.佚(一);for 七 in 1..=乻{let 也=伢[F::from(七)-1];乿[F::from(七)-1]=也;伪[F::from(七)-1]=也.专(主);主|=也;}let mut
举=[j.丂(一),G::U,G::U,G::U];let 儝=争&j.丄(一);for 七 in 1..=乻{let 兘=儝&j.亴(七);举[0]|=兘.丒()&乿[F::from(七)-1];}let mut 乵=G::U;for 丟 in 0..{let 乃=举[丟%4].专(乵);举[丟%4]=G::U;if
佸(丟,乃){return;}乵|=乃;let 丅=乃.丒().专(乵);for(僉,丙)in 伪.iter().enumerate(){举[(丟+僉+1)%4]|=丅&*丙;}if 举.iter().all(|也|也.专(乵).is_empty()){break;}}}impl 件{fn 乃(j:&I,一:F,亣:O)->件{let
乻=F::from(j.串().亢());let mut 乀=[G::U;3];let 伢=j.佚(一);乀[..乻].copy_from_slice(&伢[..乻]);let 丂=j.丂(一);let 丒=&j.map().丒[0];let mut 上=[乴;P];let mut 乐=[五;P];let
mut 举=[0u8;P];let mut 丣=0;let mut 倴=G::U;for q in 丂.iter(){上[q]=0;举[丣]=q as J;丣+=1;}if 亣&&一==j.两(){for 丏 in j.亘().iter(){let Some(七)=j.入(丏)else{continue;};let
个=G::q(丏).丒()&乀[F::from(七)-1];for q in 个.iter(){if 上[q]!=0{上[q]=0;举[丣]=q as J;丣+=1;}}}}while 丣>0{let mut 与=0;for 丈 in 1..丣{let(a,b)=(F::from(举[丈]),F::from(举[与]));if(上[a],a)<(上[b],b){与=丈;}}let
q=F::from(举[与]);丣-=1;举[与]=举[丣];倴.丧(q);for&丅 in&丒[q]{if 丅==五{break;}let 丅=F::from(丅);if 倴.三(丅)||丂.三(丅){continue;}let Some(七)=乀[..乻].iter().position(|也|也.三(丅))else{continue;};let
假=上[q]+10*(七 as C+1);if 假<上[丅]{if 上[丅]==乴{举[丣]=丅 as J;丣+=1;}上[丅]=假;乐[丅]=q as J;}}}件{上,乐}}fn path(&self,丗:F)->K<F>{let mut path=K::new();if 丗>=P||self.上[丗]==乴{return
path;}let mut q=丗;while self.乐[q]!=五{path.push(q);q=F::from(self.乐[q]);}path.reverse();path}}struct 佂{丆:K<L>,上:C,}fn 儕(j:&I,一:F,q:F)->M<J>{(1..=j.串().亢()).find(|&七|j.体(一,七,q))}fn
儹(乙:&mut I,丁:F,仐:F,丫:C,丆:&mut Vec<L>,亁:&mut i64,)->O{loop{if 乙.丛()==Some(乞::亅(丁)){return true;}if 乙.丘(丁).三(仐)&&乙.丂(丁).三(仐){return true;}let 丷=件::乃(乙,丁,false);let
上=丷.上[仐];if 上==乴||*亁+上>丫{return false;}let Some(&q)=丷.path(仐).first()else{return false;};let Some(七)=儕(乙,丁,q)else{return false;};let 世=L::事{七,x:(q%Y)as
J,y:(q/Y)as J,};if!乙.乏(世){return false;}*亁+=10*C::from(七);丆.push(世);}}fn 俢(j:&I,丁:F,僼:&[F],丫:C)->M<佂>{let mut 乙=j.clone();let mut 丆=K::new();let mut 亁=0;for&仐
in 僼{if!儹(&mut 乙,丁,仐,丫,&mut 丆,&mut 亁){return None;}}(亁<=丫).then_some(佂{丆,上:亁,})}fn 兢(j:&I,丁:F,丗:F)->C{let 丕=j.map().丕;let 丘=j.丘(丁)&丕;let 何=|mut 乆:G|loop{let
丅=乆|(乆.丒()&丘);if 丅==乆{return 乆;}乆=丅;};let mut 乆=何(j.丂(丁));let mut 个=0;while!乆.三(丗){let 乃=乆.丒().专(乆)&丕;if 乃.is_empty(){return C::MAX/20;}乆=何(乆|乃);个+=1;}个}fn
侐(j:&I,丗:F,丫:C)->M<佂>{if 丫<0||j.丛().is_some()||丗>=P||j.map().乲.三(丗){return None;}let 丁=j.两();if j.丘(丁).三(丗)&&j.丂(丁).三(丗){return Some(佂{丆:K::new(),上:0,});}if
10*兢(j,丁,丗)>丫{return None;}let mut 与=俢(j,丁,&[丗],丫);let first=件::乃(j,丁,false);let mut 乫:K<F> =(j.乫()&j.丘(1-丁)).iter().filter(|&乣|乣!=丗&&first.上[乣]!=乴).collect();乫.sort_by_key(|&乣|(j.map().乓(乣,丗),乣));乫.truncate(傌);for
乣 in 乫{if let Some(乑)=俢(j,丁,&[乣,丗],丫){if 与.as_ref().is_none_or(|乷|乑.上<乷.上){与=Some(乑);}}}与}const 傋:F=20000;#[derive(Clone)]struct 仳{丆:K<L>,上:C,丙:C,丄:C,二:C,両:C,丠:C,}#[derive(Default)]struct
使(Q);impl std::hash::Hasher for 使{fn finish(&self)->Q{self.0^(self.0>>29)}fn write(&mut self,僙:&[J]){for&僘 in 僙{self.write_u64(Q::from(僘));}}fn write_u64(&mut
self,亵:Q){self.0=(self.0 .rotate_left(5)^亵).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,亵:F){self.write_u64(亵 as Q);}}struct 侁{丙:C,丄:C,二:C,}fn
倏(j:&I,一:F)->侁{let 丂=j.丂(一);let 丄=j.丄(一)&丂;let 且=侻(j,丄);侁{丙:C::from(丂.count()),丄:且,二:C::from(((j.並()|j.乫())&丂).count()),}}struct 俘{丁:F,伔:G,乐:侁,両:C,亡:F,丫:C,伌:F,path:K<L>,丶:K<仳>,index:HashMap<优,F,BuildHasherDefault<使>>,}type
优=[Q;3];fn 兮(mut 亯:优,q:F)->优{亯[q/64]|=1<<(q%64);亯}impl 俘{fn 俽(&mut self,乙:&I,什:M<F>,佴:优,上:C,)->O{let l=self;let 丁=l.丁;let 仃=match 什{None=>乙.仪(丁),Some(q)=>G::q(q).丒(),}&l.伔;let
仃=仃.专(乙.丘(丁));let mut 乀=[G::U;3];let 乻=F::from(乙.串().亢());乀[..乻].copy_from_slice(&乙.佚(丁)[..乻]);for q in 仃.iter(){let 乻=F::from(乙.串().亢());let Some(丈)=乀[..乻].iter().position(|也|也.三(q))else{continue;};let
七=丈 as J+1;let 他=10*C::from(七);if 上+他>l.丫{continue;}if l.伌>=傋{return false;}l.伌+=1;let mut 丅=乙.clone();let 世=L::事{七,x:(q%Y)as J,y:(q/Y)as J,};if!丅.乏(世){continue;}l.path.push(世);let
丧=兮(佴,q);l.儶(&丅,丧,上+他);let 僧=l.path.len()<l.亡&&丅.丛().is_none();let 僺=!僧||l.俽(&丅,Some(q),丧,上+他);l.path.pop();if!僺{return false;}}true}fn 儶(&mut self,丬:&I,丧:优,上:C){let
l=self;let 亲=1-l.丁;let 亀=倏(丬,亲);let 丙=l.乐.丙-亀.丙;let 丄=l.乐.丄-亀.丄;if 丙<=0&&丄<=0{return;}let 二=l.乐.二-亀.二;let 両=丬.両(l.丁)-l.両;let 兲=丬.丛()==Some(乞::亅(l.丁));let
丠=if 兲{C::MAX/2}else{3*丙+丄+10*二+2*両-上};if let Some(&中)=l.index.get(&丧){if 上>=l.丶[中].上{return;}}let 丱=仳{丆:l.path.clone(),上,丙,丄,二,両,丠,};match l.index.get(&丧){Some(&中)=>l.丶[中]=丱,None=>{l.index.insert(丧,l.丶.len());l.丶.push(丱);}}}}fn
僠(j:&I,亡:F,丫:C,丐:F)->K<仳>{丸(j,亡,丫,丐).0}fn 丸(j:&I,亡:F,丫:C,丐:F)->(K<仳>,F){if j.丛().is_some()||亡==0||丐==0{return(K::new(),0);}let 丁=j.两();let 亲=1-丁;let mut
伷=俘{丁,伔:j.丘(亲)|j.丘(亲).丒(),乐:倏(j,亲),両:j.両(丁),亡,丫,伌:0,path:K::new(),丶:K::new(),index:HashMap::default(),};伷.俽(j,None,[0;3],0);let 伌=伷.伌;let mut 丶=伷.丶;丶.sort_by(|a,b|b.丠.cmp(&a.丠).then(a.上.cmp(&b.上)));丶.truncate(丐);(丶,伌)}const
仢:C=1000000;const 侃:C=200;fn 侱(j:&I,一:F)->[C;5]{let 丂=j.丂(一);let 丄=侻(j,j.丄(一)&丂);[j.下(一),3*j.両(一),4*C::from(丂.count()),丄,10*C::from((j.乫()&丂).count()),]}fn
侻(j:&I,丙:G)->C{(1..=3u8).map(|七|{10*C::from(七)*C::from((丙&j.亴(七)).count())}).sum()}fn 乚(j:&I,一:F)->C{侱(j,一).iter().sum()}fn 倗(j:&I,一:F,乶:G)->C{let 丐=j.下(一)+j.両(一)+侃;倅(j,一,俷(j,一,乶,T[1-一],丐),)}fn
倖(j:&I,一:F,乶:G)->(C,G){let 丫=j.下(一)+j.両(一);let(丷,上)=儴(j,一,乶,丫,T[1-一],丫+侃,);(倅(j,一,上),丷)}fn 倅(j:&I,一:F,上:C)->C{if 上==乴{return C::MIN;}j.下(一)+j.両(一)-上}fn
佪(伉:C)->C{伉.clamp(-侃,0)}fn 僱(j:&I,一:F,乶:[G;2],)->(C,[C;2]){let 业=1-一;倁(j,一,||{[倗(j,一,乶[0]),倗(j,业,乶[1]),]})}fn 儗(j:&I,一:F,丗:F)->O{let 不=j.丘(一);let 下=j.下(一)+C::from(不.count())+4*C::from((不&j.並()).count());let
个=下.max(0)/10;let 令=令(丗);if 个+1>=令.len()as C{return true;}let 个=个 as F;!(不&令[个]).is_empty()||!(j.丄(一)&令[个+1]).is_empty()}fn 令(丗:F)->&'static[G;2*Y-1]{static
偓:兴<[[G;2*Y-1];2]> =兴::new();let 代=偓.get_or_init(||{let mut 万=[[G::U;2*Y-1];2];for(一,令)in 万.iter_mut().enumerate(){let(億,儅)=(T[一]%Y,T[一]/Y);for q in 0..P{let
d=(q%Y).abs_diff(億)+(q/Y).abs_diff(儅);for 像 in 令.iter_mut().skip(d){像.丧(q);}}}万});&代[F::from(丗!=T[0])]}fn 倁(j:&I,一:F,亰:impl FnOnce()->[C;2],)->(C,[C;2]){let
业=1-一;match j.丛(){Some(乞::亅(似))=>{return(if 似==一{仢}else{-仢},[0,0])}Some(乞::佄)=>return(0,[0,0]),None=>{}}let mut 丠=乚(j,一)-乚(j,业);if 一==j.两()&&儗(j,业,T[一]){let
mut 丅=j.clone();丅.伨();if 丅.丛().is_none()&&僝(&丅,业,true,T[一],丅.下(业))!=乴{丠-=仢/2;}}let 亰=亰();(丠+佪(亰[0])-佪(亰[1]),亰)}
