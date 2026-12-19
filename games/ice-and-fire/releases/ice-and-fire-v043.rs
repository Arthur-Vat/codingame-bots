// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 伽=u16;type Z=u32;type Q=u64;type 伔=u128;type 亵=i32;type C=i64;type 乳=f64;type M=bool;type 乥=String;type 九=Instant;type K<T>=Vec<T>;type
O<T>=Option<T>;use std::cell::RefCell as 伾;use std::cmp::Ordering::Equal as 侼;use std::cmp::Ordering::Greater as 侽;use std::cmp::Ordering::Less as 侾;use
std::cmp::Reverse as 伕;use std::env::var as 公;use std::sync::OnceLock as 六;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const
偳:M=true;fn 價(j:&I,q:F,伸:C,丷:G,乑:C)->M{let 丁=j.两();let 乊=1-丁;let 倏=偳&&乑<=j.下(乊)+2*j.両(乊).max(0);let 伓=G::q(q)|G::q(q).丒();if!倏&&(伓&丷).is_empty(){return
false;}let(x,y)=亐(q);let mut 丬=j.clone();if!丬.乏(L::云{x,y}){return false;}if 侷(&丬,丁)<伸{return true;}倏&&佗(&丬,乊,false,T[丁])>乑}const 傚:J=2;const 傪:J=1;const
偣:J=2;const 做:M=false;fn 倸(j:&I,乊:F)->[C;P]{僙(j,乊,乶(j,乊))}fn 俷(丩:G,以:&[C;P])->G{let 什=丩.iter().map(|q|以[q]).max();let mut 与=G::U;for q in 丩.iter(){if Some(以[q])==什{与.丧(q);}}与}fn
僞(j:&I,丁:F,儊:G,q:F)->M{let 伯=!j.业(丁).三(q)&&!j.业(1-丁).三(q);伯&&(G::q(q).丒()&儊.专(j.业(丁))).is_empty()}const 傂:F=4;const 促:F=5;#[derive(Clone)]enum 丽{仴(L),仉(K<L>),}impl
丽{fn 丆(&self)->&[L]{match self{丽::仴(丕)=>std::slice::from_ref(丕),丽::仉(丆)=>丆,}}}fn 亐(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 倆(j:&I,万:&mut Vec<丽>){万.clear();if
j.丛().is_some(){return;}let 丁=j.两();let 乻=j.串().亢();let mut 举=[G::U;4];let 伡=j.余(丁);for 七 in 1..=乻{举[F::from(七)]=伡[F::from(七)-1];}for 丏 in j.亘().iter(){let
Some((严,七))=j.仜(丏)else{continue;};let 个=G::q(丏).丒()&举[F::from(七)];for 乜 in 个.iter(){let(x,y)=亐(乜);万.push(丽::仴(L::些{严,x,y}));}}let 下=j.下(丁);let 丂=j.丂(丁);let
丮=j.仪(丁);let 兙=match 傚{0=>丮,1=>{let 伟=j.map().世.专(丂).丒()&丂;丮.专(丂)|伟}_=>丮.专(丂),};for 七 in 1..=乻{let 上=10*C::from(七);if 下<上{break;}let mut 丘=兙&举[F::from(七)];for
儌 in 1..七{丘=丘.专(举[F::from(儌)]);}let 元=做&&七==1&&j.乁()>=佈;for q in 丘.iter(){if 元&&僞(j,丁,举[1],q){continue;}let(x,y)=亐(q);万.push(丽::仴(L::事{七,x,y}));}}if 下>=亨{let
乀=j.业(丁)&丮&j.仏();if j.串().位(){let mut 丩=乀&j.map().丩;if 丩.count()>=2{丩=俷(丩,&倸(j,1-丁));}for q in 丩.iter(){let(x,y)=亐(q);万.push(丽::仴(L::亩{x,y}));}}if j.串().伜(){let
伟=j.map().世.专(j.业(丁)).丒();let 丘=(乀&伟).专(j.map().丩);let 丷=丷(j,1-丁);let 伸=C::from((丷&j.丂(丁)).count());let 乑=佗(j,1-丁,false,T[丁]);let 乇={G::U};for q in 丘.iter().filter(|&q|{let
伓=G::q(q)|G::q(q).丒();!(伓&乇).is_empty()||價(j,q,伸,丷,乑)}){let(x,y)=亐(q);万.push(丽::仴(L::云{x,y}));}}}let 僸=match 傪{1=>亨,2=>10,_=>C::MAX,};if 下>=僸{let 丷=丷(j,1-丁);let
伯=j.map().世.专(j.业(丁)|j.业(1-丁));for 丏 in(j.亘()&丷).iter(){let Some((严,七))=j.仜(丏)else{continue;};let 个=G::q(丏).丒()&举[F::from(七)]&伯;let(侙,侚)=亐(丏);let 伀={if
j.map().丩.三(丏){continue;}L::云{x:侙,y:侚}};for 乜 in 个.iter(){let(x,y)=亐(乜);万.push(丽::仉(vec![L::些{严,x,y},伀]));}}}if 下>=亨&&j.串().伜(){僮(j,&举,万);}for 丱 in 俺(j,促,下,傂){if
丱.丆.len()>1{万.push(丽::仉(丱.丆));}}if let Some(乑)=侏(j,T[1-丁],下){if 乑.丆.len()>1{万.push(丽::仉(乑.丆));}}}fn 僮(j:&I,举:&[G;4],万:&mut Vec<丽>){let 丁=j.两();let 乊=1-丁;let
丷=丷(j,乊);let 丯=j.业(丁);let 东=j.业(乊);let 伟=东.丒();let 丩=j.map().丩;for 丏 in(j.亘()&丷&j.丂(丁)).iter(){if 丩.三(丏){continue;}let Some((严,七))=j.仜(丏)else{continue;};let
僇=j.map().乓(丏,T[乊]);let 个=G::q(丏).丒()&举[F::from(七)];let(侙,侚)=亐(丏);for 乜 in 个.iter(){let 侉=match 偣{1=>丯.三(乜)&&j.map().乓(乜,T[乊])>僇,2=>丯.三(乜)&&伟.三(乜),_=>丯.三(乜)||(东.三(乜)&&乜!=T[乊]),};if!侉{continue;}let(x,y)=亐(乜);万.push(丽::仉(vec![L::些{严,x,y},L::云{x:侙,y:侚},]));}}}const
俖:F=1<<10;const 來:F=40;type 偢=([Q;來],K<仲>);thread_local!{static 係:RefCell<K<O<偢>>> =RefCell::new(vec![None;俖]);}fn 俺(j:&I,亡:F,丫:C,丐:F)->K<仲>{let(亯,hash)=亯(j,亡,丫,丐);let
产=(hash as F)&(俖-1);let 依=係.with(|c|match&c.borrow()[产]{Some((k,丶))if*k==亯=>Some(丶.clone()),_=>None,});if let Some(丶)=依{return 丶;}let 丶=僚(j,亡,丫,丐);係.with(|c|c.borrow_mut()[产]=Some((亯,丶.clone())));丶}fn
亯(j:&I,亡:F,丫:C,丐:F)->([Q;來],Q){let 丁=j.两();let 亲=1-丁;let 倽=j.丄(丁).专(j.丂(丁));let 人=j.丄(亲)|倽;let mut k=[0u64;來];let mut i=0;let mut 乢=|b:G|{k[i..i+3].copy_from_slice(&b.仱());i+=3;};乢(j.业(亲));乢(j.丂(亲));乢(j.丄(亲));for
七 in 1..=3u8{乢(j.仅(七)&人);}乢(j.並());乢(j.乫());乢(j.业(丁));乢(j.丂(丁));乢(倽);乢(j.map().世);k[36]=j.下(丁)as Q;k[37]=j.両(丁)as Q;k[38]=丫 as Q;let 丛=match j.丛(){None=>0,Some(乞::佃)=>1,Some(乞::亅(伻))=>2+伻
as Q,};k[39]=丁 as Q|(j.串()as Q)<<2|丛<<8|(亡 as Q)<<16|(丐 as Q)<<32;let mut h:Q=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
佈:Z=9;const 俑:J=2;const 傶:C=5;fn 乶(j:&I,一:F)->G{侦(j,一,俑)}fn 侦(j:&I,一:F,丏:J)->G{let mut 乶=G::U;if 丏>3{return 乶;}for 七 in 丏.max(1)..=3{乶|=j.仅(七);}乶&j.丄(一)&j.丂(一)}fn
丷(j:&I,乚:F)->G{let 丫=j.下(乚)+j.両(乚);儭(j,乚,乶(j,乚),丫)}fn 仧(j:&I,一:F)->G{丷(j,1-一)&j.丂(一)}fn 侷(j:&I,一:F)->C{C::from(仧(j,一).count())}const 俐:C=4;fn 儒(丘:C)->C{丘/俐}const
傍:C=100;fn 並(j:&I,一:F,仧:G)->C{let 丂=j.丂(一);let 代=j.並()&丂;let safe=C::from(代.专(仧).count());let 乇=C::from((代&仧).count());let 丘=C::from(丂.count());let 俥=if
j.乁()<=偟{丘/偞+偝}else{儒(丘)};俥*safe+俥*傍*乇/100}fn 偁(j:&I,一:F)->C{{return 0;}}const 偟:Z=15;const 偝:C=6;const 偞:C=俐;const 傥:C=2;const 傦:J=3;fn 偊(j:&I,一:F)->C{let
丂=j.丂(一);let 乊={j.丂(1-一)};let[a,b,c]=丂.仱();let[e,f,g]=乊.仱();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^一
as Q).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let 丈=(hash as F)&(俛-1);僀.with(|亷|{let mut 亷=亷.borrow_mut();let 产=&mut 亷[丈];if 产.0==丂&&产.1==乊&&产.2==一
as J+1{return 产.3;}let 且={let 世=j.map().世;let mut 丮=乊&世;for _ in 0..傦{丮=(丮|丮.丒())&世;}兤(丂,T[一],丮)};*产=(丂,乊,一 as J+1,且);且})}const 俛:F=1<<15;thread_local!{static
僀:伾<K<(G,G,J,C)>> =伾::new(vec![(G::U,G::U,0,0);俛]);}fn 倣(丂:G)->G{let n=丂.佭();let s=丂.佮();let e=丂.倳();let w=丂.倴();let 儗=e.佭();let 儚=w.佭();let 儸=e.佮();let
兌=w.佮();let 儂=[n&儗&e,e&儸&s,s&兌&w,w&儚&n];let 仇=|a:G,b:G|(a|b).专(a&b);let 俞=|[a,b,c,d]:[G;4]|{let(倭,俨)=(仇(a,b),a&b);let(倮,俪)=(仇(c,d),c&d);let t=倭&倮;let 俩=仇(俨,俪);(仇(倭,倮),仇(俩,t),(俨&俪)|(t&俩))};let(僺,倊,僻)=俞([n,e,s,w]);let(僤,俽,僥)=俞(儂);let
俢=僤.专(僺);let 偏=仇(倊,俽);let 僛=仇(偏,俢);let 僈=俽.专(倊)|俢.专(偏);let 僜=仇(仇(僻,僥),僈);丂&(僛|僜)}fn 兤(丂:G,买:F,丮:G)->C{if!丂.三(买){return 0;}let 乪=丂.count();let mut 之=(倣(丂)&丮).专(G::q(买));let
mut 亖=0i64;let mut 什=0i64;let mut 保=|临:G|{let 丱=C::from(乪-1-临.count());if 丱>0{亖+=4;什=什.max(4*丱);}};let mut 主=G::q(买);while!之.is_empty(){let 亟=(主.丒()&丂).专(主);if
亟.is_empty(){for _ in 之.iter(){保(主);}break;}for v in(亟&之).iter(){let 乩=丂.专(G::q(v));let mut 临=主;loop{let 丅=(临|临.丒())&乩;if 丅==临{break;}临=丅;}保(临);}之=之.专(亟);主|=亟;}let
且=(亖+什)/4;debug_assert_eq!(且,入(丂,买,丮));且}fn 入(丂:G,买:F,丮:G)->C{if!丂.三(买){return 0;}let 乪=丂.count();let mut 亖=0i64;let mut 什=0i64;for v in(倣(丂)&丮).iter(){if
v==买{continue;}let 乩=丂.专(G::q(v));let mut 临=G::q(买);loop{let 丅=(临|临.丒())&乩;if 丅==临{break;}临=丅;}let 丱=C::from(乪-1-临.count());if 丱>0{亖+=4;什=什.max(4*丱);}}(亖+什)/4}fn
儼(j:&I,一:F)->C{傥*(偊(j,1-一)-偊(j,一))}fn 俻(j:&I,一:F)->C{if j.下(一)+j.両(一)>=0{return 0;}侺(j,j.丄(一)&j.丂(一))}const 傁:C=15;const 傾:[C;2]=[3,1];const 傼:[C;2]=[4,20];fn
仯(j:&I,一:F)->[C;2]{let 丄=j.丄(一)&j.丂(一);[2,3].map(|七|C::from((丄&j.仅(七)).count()))}fn 偀(j:&I,一:F)->C{let[假,兑]=仯(j,一);let 俣=|七:F|(3-傾[七])*傼[七];-傁*假+俣(0)*假+俣(1)*兑}const
偲:C=0;const 偵:C=2;const 側:C=100;fn 倹(伈:C)->C{if 伈<0{return 0;}偲+偵*伈.min(側)/2}const 侁:J=2;const 偸:C=2;const 俍:C=4;const 偷:J=3;fn 亾(j:&I,一:F)->C{let 世=j.map().世;let
mut 丄=G::U;for 七 in 1..=偷.min(3){丄|=j.仅(七);}let 丄=丄&j.丄(一)&j.丂(一);let mut 仆=世.专(j.业(一));let mut 人=G::U;let mut 个=0;for 乓 in 1..=俍{仆=(仆|仆.丒())&世;let 仑=(丄&仆).专(人);个+=(乓-1)*C::from(仑.count());人|=仑;}个+=俍*C::from(丄.专(人).count());偸*个}const
傱:C=2;const 傮:Z=9;const 傭:C=3;const 傯:M=false;const 傰:C=0;fn 佱(j:&I,一:F)->C{克(j,一,(傱,傮,傭,傯,傰),)}fn 克(j:&I,一:F,(丟,丏,亸,伀,倞):(C,Z,C,M,C),)->C{if 丟==0||j.乁()<丏{return
0;}let 世=j.map().世;let mut 丄=j.丄(一)&j.丂(一)&j.仅(1);if 伀{let mut 丮=j.丄(1-一);for _ in 0..2{丮=(丮|丮.丒())&世;}丄=丄.专(丮);}if 丄==G::U{return 0;}let 偃=j.乿(一,1).专(j.业(一));let
儳=j.业(一)|偃;let mut 仆=偃;let mut 人=G::U;let mut 个=0;let mut 借=0;for 乓 in 1..亸{仆=(仆|仆.丒())&儳;let 仑=(丄&仆).专(人);个+=(乓-1)*C::from(仑.count());if 乓==1&&倞!=0&&一==j.两(){借=C::from((仑&j.亘()).count());}人|=仑;}个+=(亸-1)*C::from(丄.专(人).count());丟*个+倞*借}fn
亼(j:&I,一:F)->C{{return 0;}}fn 俸(j:&I,一:F)->C{{return 0;}}fn 倷(j:&I,一:F,仧:G)->C{{return 0;}}const 偼:C=5;const 偽:C=6;fn 仕(j:&I,一:F)->C{if j.乁()<佈{return
0;}let 儠=j.丄(一)&j.丂(一)&j.仅(1);偽*(C::from(儠.count())-偼).max(0)}const 傿:C=8;fn 习(j:&I,一:F)->(G,G){let 丂=j.丂(一);let 亞=丂&j.业(1-一).丒();let 乫=j.乫()&丂;(亞,亞&(乫|乫.丒()))}fn
偉(j:&I,一:F)->C{傿*C::from(习(j,一).1 .count())}const 偩:C=4;const 偨:C=0;const 偪:Z=14;const 偧:C=2;fn 仰(j:&I,一:F)->C{{return 0;}}struct 俌{世:G,乺:G,书:G,}thread_local!{static
偫:伾<O<俌>> =const{伾::new(None)};}fn 僴(j:&I)->(G,G){偫.with(|q|{let mut 乤=q.borrow_mut();let 世=j.map().世;if 乤.as_ref().is_none_or(|z|z.世!=世){let 仭=仭(j);let
mut 乺=G::U;for c in 世.iter(){if 仭[c]<=偧{乺.丧(c);}}*乤=Some(俌{世,乺,书:佤(j),});}乤.as_ref().map_or((G::U,G::U),|z|(z.乺,z.书))})}fn 仐(j:&I,一:F)->C{if j.乁()>偪{return
0;}let(乺,书)=僴(j);let mut 乪=0;let 丣=|也:G|C::from(也.count());let(为,东)=(j.丂(一),j.丂(1-一));乪+=偩*(丣(为&乺)-丣(东&乺));乪+=偨*(丣(为&书)-丣(东&书));乪}fn 僱(j:&I,一:F)->C{{return
0;}}const 俘:F=17;const 僁:[C;俘]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn 亍(佴:C,休:C)->C{if 休==100{佴}else{佴*休/100}}fn 僨(j:&I,一:F)->C{let(亯,hash)=僩(j,一);let
产=(hash as F)&(俉-1);let 依=俈.with(|亷|{let 亷=亷.borrow();let(k,v)=&亷[产];(*k==亯).then_some(*v)});if let Some(且)=依{return 且;}let 且=僪(j,一,&僁);俈.with(|亷|亷.borrow_mut()[产]=(亯,且));且}const
俉:F=1<<12;const 佄:F=45;thread_local!{static 俈:伾<K<([Q;佄],C)>> =伾::new(vec![([Q::MAX;佄],0);俉]);}fn 僩(j:&I,一:F)->([Q;佄],Q){let mut k=[0u64;佄];let mut i=0;let
mut 乢=|b:G|{k[i..i+3].copy_from_slice(&b.仱());i+=3;};for s in 0..2{乢(j.业(s));乢(j.丂(s));乢(j.丄(s));}for 七 in 1..=3u8{乢(j.仅(七));}乢(j.並());乢(j.乫());乢(j.亘());乢(j.map().世);乢(j.map().丩);k[39]=j.下(0)as
Q;k[40]=j.下(1)as Q;k[41]=j.両(0)as Q;k[42]=j.両(1)as Q;k[43]=(一 as Q)|(j.两()as Q)<<2|(j.串()as Q)<<4|Q::from(j.乁())<<8;let 丛=match j.丛(){None=>0,Some(乞::佃)=>1,Some(乞::亅(伻))=>2+伻
as Q,};k[44]=丛;let mut h:Q=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}#[inline(always)]fn 僪(j:&I,一:F,w:&[C;俘])->C{let
乶=[侦(j,一,侁),侦(j,1-一,侁),];let 倅=俑==侁;let mut 侭=[G::U;2];let(丠,亰)=if 倅{倀(j,一,||{let(丯,儢)=倔(j,一,乶[0]);let(东,兏)=倔(j,1-一,乶[1]);侭=[儢,兏];[丯,东]})}else{僫(j,一,乶)};let
债=倹(亰[0])-倹(亰[1]);if j.丛().is_some(){return 丠+债;}let mut 丠=丠+亍(债,w[6]);if w[..6].iter().any(|&x|x!=100){let 丯=侱(j,一);let 东=侱(j,1-一);for i in 0..5{let 佨=丯[i]-东[i];丠+=亍(佨,w[i])-佨;}let
値=佩(亰[0])-佩(亰[1]);丠+=亍(値,w[5])-値;}let(丯,东)=if 倅{(侭[1]&j.丂(一),侭[0]&j.丂(1-一),)}else{(仧(j,一),仧(j,1-一))};let 伸=C::from(东.count())-C::from(丯.count());丠-佱(j,一)+佱(j,1-一)-亼(j,一)+亼(j,1-一)-俸(j,一)+俸(j,1-一)-仕(j,一)+仕(j,1-一)-偁(j,一)+偁(j,1-一)+倷(j,一,丯)-倷(j,1-一,东)+亍(-2*俻(j,一)+2*俻(j,1-一),w[7])+亍(儼(j,一),w[8])+亍(偀(j,一)-
偀(j,1-一),w[9],)+亍(-亾(j,一)+亾(j,1-一),w[10])+亍(傶*伸/4,w[11])+亍(並(j,一,丯)-並(j,1-一,东),w[12],)+亍(偉(j,一)-偉(j,1-一),w[13])+亍(仐(j,一),w[14])+亍(仰(j,一),w[15])+亍(僱(j,一),w[16])}const
傌:Z=16;const 偺:J=0;const 偠:J=0;const 偡:Z=20;const 储:J=0;fn 倁(丑:Z)->M{(佈..=偡).contains(&丑)}fn 儀(丑:Z)->M{(佈..=傌).contains(&丑)}fn 儵(j:&I)->G{let 丁=j.两();(j.丂(丁)&j.仏()&j.map().丩).专(丷(j,1-丁))}fn
僘(j:&I)->O<F>{let 丩=儵(j);if 丩.is_empty(){return None;}let 以=倸(j,1-j.两());俷(丩,&以).iter().next()}fn 兄(j:&I)->(I,K<L>){let mut 丬=j.clone();let mut 並=K::new();{return(丬,並);}}fn
儁(j:&I)->(I,K<L>){let mut 丬=j.clone();let mut 並=K::new();{return(丬,並);}}fn 儹(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 低(j:&I,丆:&[L])->O<I>{let
mut 丅=j.clone();丆.iter().all(|&c|丅.乏(c)).then_some(丅)}fn 兗(j:&I,丌:&[L])->K<L>{let 丁=j.两();let mut 丌=丌.to_vec();for i in 0..丌.len(){if!matches!(丌[i],L::云{..}){continue;}let
mut 偍=丌.clone();偍.remove(i);let(Some(偌),Some(偎))=(低(j,&丌),低(j,&偍))else{continue;};if 侷(&偎,丁)>侷(&偌,丁)||佗(&偎,1-丁,false,T[丁])<佗(&偌,1-丁,false,T[丁]){continue;}let
Some(乍)=低(j,&丌[..i]).and_then(|中|僘(&中))else{continue;};let(x,y)=亐(乍);let mut 丹=丌.clone();丹[i]=L::亩{x,y};if 低(j,&丹).is_some(){丌=丹;}}丌}struct 傴{兲:傻,丄:K<(Z,F,[J;偻])>,}const
伿:F=1;const 傟:F=0;const 俆:O<F> =None;const 偛:乳=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亄{仸,佂,俋,}#[derive(Clone,Copy)]struct 但{于:Z,了:F,仗:F,仨:亄,乀:M,}const
傏:乳=1000.0;const 偦:伔=50;const 傀:乳=4000.0;const 偿:O<但> =Some(但{于:100,了:2,仗:2,仨:亄::仸,乀:true,});const 傑:O<(C,F)> =Some((15,99));const 傊:F=8*伿;const 傞:F=3*伿;const
傃:F=32*伿;const 傠:Q=300*伿 as Q;const 偙:乳=0.75;const 偯:O<Z> =Some(7);const 偭:M=false;const 偬:C=10;const 偮:Z=6;#[derive(Clone,Copy)]struct 乖{乛:O<九>,丳:O<九>,乒:O<九>,予:Q,}#[derive(Default)]struct
佉{丆:K<L>,侒:F,享:Q,丝:F,丢:F,修:F,京:F,丠:O<C>,乃:M,倾:M,伴:F,}#[derive(Clone)]struct 乹{丆:K<L>,伣:C,}struct 亜{丆:K<L>,丞:I,first:O<Q>,不:O<K<乹>>,}type 仳=HashMap<Q,C,BuildHasherDefault<佾>>;struct
件{丁:F,么:M,丐:乖,享:Q,企:仳,付:O<K<丽>>,佰:M,乔:O<伖>,份:(F,F),仃:K<(F,C)>,}const 催:C=0;const 傜:C=25;const 偔:M=true;const 偓:M=false;const 偒:O<J> =None;fn 仃(j:&I,丁:F)->K<(F,C)>{j.丄(1-丁).iter().filter_map(|q|{j.仜(q).map(|(_,七)|(q,10*C::from(七)))}).collect()}fn
儰(仃:&[(F,C)],丞:&I,丁:F)->C{let(丯,东)=(丞.业(丁),丞.丂(1-丁));仃.iter().filter(|&&(q,_)|丯.三(q)||!东.三(q)).map(|&(_,上)|上).sum()}fn 働(j:&I,丝:&[乹],万:&mut Vec<丽>){let
仗=丝.iter().map(|乕|乕.丆.as_slice());僎(j,仗,(偔,偓,偒),万,);}fn 僎<'a>(j:&I,仗:impl Iterator<Item=&'a[L]>,(乫,丒,七):(M,M,O<J>),万:&mut Vec<丽>,){let 丁=j.两();let 为=j.丂(丁);let
mut 伨=G::U;for 乕 in 仗{for 丕 in 乕{if let L::事{x,y,..}|L::些{x,y,..}=*丕{let q=F::from(y)*Y+F::from(x);if 为.三(q){伨|=G::q(q);}}}}if 伨.is_empty(){return;}let
乀=j.仏()&为;let 下=j.下(丁);let 倥=|丕:L,万:&mut Vec<丽>|{if!万.iter().any(|a|a.丆()==[丕]){万.push(丽::仴(丕));}};if 乫&&下>=亨&&j.串().伜(){let mut 丘=伨;if 丒{丘|=伨.丒();}for
q in(丘&乀).专(j.map().丩).iter(){let(x,y)=亐(q);倥(L::云{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.串().亢()){if 下>=10*C::from(七){for q in(伨&乀).iter(){let(x,y)=亐(q);倥(L::事{七,x,y},万);}}}}fn
例(j:&mut I,丆:&[L])->M{丆.iter().all(|&丕|j.乏(丕))}fn 亗(丆:&[L])->Q{let mut hash:Q=0xcbf29ce484222325;for 丕 in 丆{let(亇,a,b,c)=match*丕{L::些{严,x,y}=>(1,Q::from(严),x,y),L::事{七,x,y}=>(2,Q::from(七),x,y),L::亩{x,y}=>(3,0,x,y),L::云{x,y}=>(4,0,x,y),};let
亴=亇|a<<8|Q::from(b)<<40|Q::from(c)<<48;hash=(hash^亴).wrapping_mul(0x0100000001b3);}hash}fn 伛(丞:&I,乕:&[L])->I{let mut 丅=丞.clone();丅.伧();for&丕 in 乕{丅.乏(丕);}丅.伧();丅}fn
仒(j:&I)->O<K<L>>{let 丁=j.两();let 丗=T[1-丁];let 伒=|丹:&I|丹.丛()==Some(乞::亅(丁));for q in j.亘().iter(){if j.map().乓(q,丗)!=1{continue;}let Some((严,_))=j.仜(q)else{continue;};let(x,y)=亐(丗);let
丕=L::些{严,x,y};let mut 丹=j.clone();if 丹.乏(丕)&&伒(&丹){return Some(vec![丕]);}}let 乑=侏(j,丗,j.下(丁))?;let mut 丹=j.clone();(例(&mut 丹,&乑.丆)&&伒(&丹)).then_some(乑.丆)}fn
兊(j:&I,一:F,乬:C)->M{let 上=俵(j,一,j.丄(一),T[1-一]);上!=乴&&j.下(一)+乬*j.両(一)>=上}fn 倿(j:&I)->M{let 丁=j.两();{return false;}}impl 件{fn 俦(&self,丞:&I)->M{self.佰&&丞.丛()!=Some(乞::亅(self.丁))&&!兊(丞,self.丁,催)}fn
亁(&self)->M{self.享>=self.丐.予||self.丐.乛.is_some_and(|t|九::now()>=t)}fn 丠(&mut self,丞:&I,丝:&[乹],传:C)->C{self.享+=1;self.佪(丞,丝,传)}fn 佪(&self,丞:&I,丝:&[乹],传:C)->C{let
l=self;if 丞.丛()==Some(乞::亅(l.丁)){return 仢;}let 亻=l.亻(丞);if 丝.is_empty(){return l.且(丞).saturating_add(亻);}let 传=传.saturating_sub(亻);let mut 仟=C::MAX;for
乕 in 丝{仟=仟.min(l.且(&伛(丞,&乕.丆)));if 仟<=传{break;}}仟.saturating_add(亻)}fn 亻(&self,丞:&I)->C{if self.仃.is_empty(){return 0;}儰(&self.仃,丞,self.丁)*傜/100}fn 且(&self,j:&I)->C{let
住=僨(j,self.丁);match&self.乔{Some(乔)if j.丛().is_none()=>住+乔.佴(j,self.丁),_=>住,}}fn 佯(&self,买:&I,久:&I)->O<傴>{{None}}fn 俟(&self,乮:&mut Vec<丽>){if let Some(乔)=&self.乔{for
儦 in&乔.伴{乮.push(丽::仉(儦.clone()));}}}#[allow(clippy::too_many_arguments)]fn 儥(&mut self,久:&I,仼:C,乮:&[丽],义:&[(C,F)],乵:&mut[M],丝:&[乹],仾:&mut 仳,価:M,)->(O<(F,I,C)>,M){let
mut 与=None;let mut 佐=仼;for&(佦,丈)in 义{if 乵[丈]{continue;}if 価&&佦!=C::MAX&&佦<=佐-仼{return(与,true);}if self.亁(){return(与,false);}乵[丈]=true;let 丆=乮[丈].丆();let
mut 丅=久.clone();if!例(&mut 丅,丆)||self.俦(&丅){仾.insert(亗(丆),C::MIN/4);continue;}let 丠=self.丠(&丅,丝,佐);仾.insert(亗(丆),丠-仼);if 丠>佐{佐=丠;与=Some((丈,丅,丠));}}(与,false)}fn
体(&mut self,买:&I,丝:&[乹],伝:&[Q],僔:M)->亜{let l=self;let mut first=None;let mut 久=买.clone();let mut 丆=K::new();let mut 仼=l.丠(&久,丝,C::MIN);let mut 仾=仳::default();let
mut 乮=K::new();let mut 义=K::new();while 久.丛().is_none()&&!l.亁(){if 丆.is_empty()&&僔{match&l.付{Some(付)=>乮.clone_from(付),None=>{倆(&久,&mut 乮);if let Some(乔)=l.乔.as_ref().filter(|g|g.儜){乮.push(丽::仉(乔.丌.clone()));}l.俟(&mut
乮);l.付=Some(乮.clone());}}}else{倆(&久,&mut 乮);l.俟(&mut 乮);}働(&久,丝,&mut 乮);let 佯=l.佯(买,&久);义.clear();for(丈,亝)in 乮.iter().enumerate(){let k=亗(亝.丆());let 佦=仾.get(&k).or(l.企.get(&k)).copied();义.push((佦.unwrap_or(C::MAX),丈));}let
mut 侬=false;if!侬{义.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乵=vec![false;乮.len()];if 丆.is_empty(){for(丈,亝)in 乮.iter().enumerate(){乵[丈]=伝.contains(&亗(亝.丆()));}}let
mut 与=None;for 価 in[true,false]{let(丶,儿)=l.儥(&久,仼,&乮,&义,&mut 乵,丝,&mut 仾,価,);与=丶;if 与.is_some()||!儿{break;}}let Some((丈,丅,丠))=与 else{break;};if 丆.is_empty(){first=Some(亗(乮[丈].丆()));}丆.extend_from_slice(乮[丈].丆());久=丅;仼=丠;}for(k,亮)in
仾{let 倌=l.企.entry(k).or_insert(亮);*倌=(*倌).max(亮);}亜{丆,丞:久,first,不:None,}}fn 仗(&self,丞:&I)->K<K<L>>{let mut 丅=丞.clone();丅.伧();let mut 万=K::new();if 丅.丛().is_some(){return
万;}let 么=丅.两();let 下=丅.下(么);if let Some(乑)=侏(&丅,T[self.丁],下){万.push(乑.丆);}for 丱 in 俺(&丅,促+傟,下,傞){万.push(丱.丆);}let mut 倇=K::new();僶(&丅,&mut 倇);万.push(倇);let
mut 东=件{丁:么,么:true,丐:乖{予:傠,..self.丐},享:0,企:仳::default(),付:None,佰:false,乔:None,份:(0,0),仃:K::new(),};万.push(东.体(&丅,&[],&[],true).丆);万.retain(|丆|!丆.is_empty());万}fn
俠(&self,丞:&I)->K<乹>{self.仗(丞).into_iter().map(|丆|{let 伣=self.且(&伛(丞,&丆));乹{丆,伣}}).collect()}fn 京(&mut self,买:&I,亝:&丽,丝:&[乹])->O<亜>{let mut 丬=买.clone();if!例(&mut
丬,亝.丆())||self.俦(&丬){return None;}self.享+=1;let 乩=self.体(&丬,丝,&[],false);let mut 丆=亝.丆().to_vec();丆.extend_from_slice(&乩.丆);Some(亜{丆,丞:乩.丞,first:Some(亗(亝.丆())),不:None,})}fn
伪(&self,丌:&亜,丝:&[乹])->C{let 丠=self.佪(&丌.丞,丝,C::MIN);match&丌.不{Some(不)if!不.is_empty()=>丠.min(self.佪(&丌.丞,不,C::MIN)),_=>丠,}}}impl 件{fn 僠(&mut self,丢:&[亜],乌:&[O<C>],丝:&[乹],(乱,亂):(O<F>,F),丐:乖,乃:&mut
乾,)->O<F>{let 乱=乱?;let 儷=|丈:F|乌[丈].unwrap_or(C::MIN);let mut 义:K<F> =(0..丢.len()).collect();义.sort_by_key(|&丈|伕(儷(丈)));let mut 了:K<F> =义.into_iter().take(亂).collect();if!了.contains(&乱){了.push(乱);}let
mut 亠:K<K<I>> =K::new();for&丈 in&了{let 丌=&丢[丈];let mut 倻=K::new();if 丌.丞.丛().is_none(){let mut 主:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for 乕 in
丝.iter().chain(不){if!主.contains(&乕.丆.as_slice()){主.push(&乕.丆);倻.push(伛(&丌.丞,&乕.丆));}}}亠.push(倻);}let 乪:F=亠.iter().map(K::len).sum();self.份=(了.len(),乪);let
mut 之=乪;let mut 与:O<(C,M,F)> =None;for(乨,&丈)in 了.iter().enumerate(){let mut 乒=if 亠[乨].is_empty(){self.伪(&丢[丈],丝)}else{C::MAX};for 仨 in&亠[乨]{let 且=self.儅(仨,丐,之,乃);之-=1;乒=乒.min(且);}let
亗=(乒,丈==乱,伕(乨));let 侍=与.is_none_or(|(d,t,r)|亗>(d,t,伕(r)));if 侍{与=Some((乒,丈==乱,乨));}}与.map(|(_,_,乨)|了[乨])}fn 儅(&self,j:&I,丐:乖,之:F,乃:&mut 乾,)->C{if j.丛().is_some(){return
self.且(j);}let 于=之.max(1);let 伆=match 丐.乒{Some(乒)=>{let 亀=九::now();let 仮=乒.saturating_duration_since(亀).div_f64(于 as 乳);乖{乛:Some(亀+仮.mul_f64(0.6)),丳:Some(亀+仮),乒:None,予:Q::MAX,}}None=>乖{乛:None,丳:None,乒:None,予:(丐.予/于
as Q).max(1),},};let 丨=侶(j,伆,乃,None,(None,None));丨.丠.unwrap_or_else(||self.且(j))}}fn 儘(乌:&[O<C>],侯:&[M],(乷,丈):(C,F),丮:C,mut 佣:impl FnMut(F)->C,)->O<F>{let
mut 任=(佣(丈),丈);for(丙,丠)in 乌.iter().enumerate(){let 佔=丠.is_some_and(|丠|丠>=乷.saturating_sub(丮));if 丙==丈||!佔||!侯[丙]{continue;}let 且=佣(丙);if 且>任.0{任=(且,丙);}}(任.1!=丈).then_some(任.1)}fn
儇(丐:乖,于:Z)->乖{let 亀=九::now();let 佨=乳::from(于)/100.0;let 丱=|t:九|亀+t.saturating_duration_since(亀).mul_f64(佨);乖{乛:丐.乛.map(丱),丳:丐.丳.map(丱),乒:None,予:(伔::from(丐.予)*伔::from(于)/100).max(1)as
Q,}}impl 件{fn 儙(&self,丢:&[亜],乌:&[O<C>],丝:&[乹],(乷,丈):(C,F),(丮,仟):(C,F),)->O<F>{let l=self;let 佣=|丌:&亜|{if 丌.丞.丛()==Some(乞::亅(l.丁)){return 仢;}let 亻=l.亻(&丌.丞);let
不=丌.不.as_deref().unwrap_or(&[]);let mut 仞:K<C> =丝.iter().chain(不).map(|乕|l.且(&伛(&丌.丞,&乕.丆))).collect();if 仞.is_empty(){return l.且(&丌.丞).saturating_add(亻);}仞.sort_unstable();仞.truncate(仟.max(1));let
伎:C=仞.iter().fold(0i64,|a,&v|a.saturating_add(v));(伎/仞.len()as C).saturating_add(亻)};let 侯:K<M> =丢.iter().map(|丌|丌.不.is_some()).collect();儘(乌,&侯,(乷,丈),丮,|i|佣(&丢[i]))}fn
儈(&self,丢:&[亜],乌:&[O<C>],丝:&[乹],(乱,乧):(O<F>,但),(亭,乃):(乖,&mut 乾),)->O<F>{let 乱=乱?;let 伈=Duration::from_secs_f64(傀/1e6*佶().min(100.0),);let 亭=乖{丳:亭.丳.map(|丳|丳.checked_sub(伈).unwrap_or(丳)),..亭};let
亇=if 乧.仨==亄::佂{亄::佂}else{亄::仸};let mut 义:K<F> =(0..丢.len()).filter(|&丈|丈!=乱&&乌[丈].is_some()).collect();义.sort_by_key(|&丈|伕(乌[丈]));let 了:K<F> =std::iter::once(乱).chain(义).take(乧.了.max(1)).collect();let
mut 亠:K<K<I>> =K::new();for&丈 in&了{let 丌=&丢[丈];let mut 亳:K<(C,I)> =K::new();if 丌.丞.丛().is_none(){let mut 主:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for
乕 in 丝.iter().chain(不){if!主.contains(&乕.丆.as_slice()){主.push(&乕.丆);let 丬=伛(&丌.丞,&乕.丆);亳.push((self.且(&丬),丬));}}}亳.sort_by_key(|(伣,_)|*伣);亳.truncate(乧.仗.max(1));亠.push(亳.into_iter().map(|(_,丬)|丬).collect());}let
乪:F=亠.iter().map(K::len).sum();let 兜=if 乧.乀{伔::from(亭.予)*偦/100}else{伔::from(亭.予)*伔::from(100-乧.于.min(100))/100};let 儑=Duration::from_secs_f64(傏/1e6*佶().min(100.0),);let
僦=(兜/乪.max(1)as 伔).max(1)as Q;let mut 之=乪;let mut 与:O<(C,M,F)> =None;for(乨,&丈)in 了.iter().enumerate(){let mut 乒=if 亠[乨].is_empty(){self.伪(&丢[丈],丝)}else{C::MAX};let
倃=|之:F|match 亭.丳{Some(丳)if 乧.乀=>{丳.saturating_duration_since(九::now()).div_f64(之.max(1)as 乳)>=儑}_=>true,};let mut 亇=亇;let mut 俯=true;if 乧.乀&&亇==亄::仸&&!亠[乨].is_empty()&&!倃(之){if
乧.仨==亄::俋{亇=亄::佂;}else if 乨==0{return None;}else{之-=亠[乨].len();continue;}}for 仨 in&亠[乨]{if 亭.丳.is_some_and(|丳|九::now()>=丳){return 与.map(|(_,_,乨)|了[乨]);}if
亇==亄::仸&&!倃(之){俯=false;之-=1;continue;}let mut 伆=乖{乛:None,丳:None,乒:None,予:僦,};if let Some(丳)=亭.丳{let 亀=九::now();let 仮=丳.saturating_duration_since(亀).div_f64(之.max(1)as
乳);let 乛=if 亇==亄::仸{0.6}else{0.9};伆.乛=Some(亀+仮.mul_f64(乛));伆.丳=Some(亀+仮);伆.予=Q::MAX;}let 且=self.儆(仨,亇,伆,乃);之-=1;乒=乒.min(且);}if!俯{if 乨==0{return None;}continue;}let
亗=(乒,丈==乱,伕(乨));let 侍=与.is_none_or(|(d,t,r)|亗>(d,t,伕(r)));if 侍{与=Some((乒,丈==乱,乨));}}与.map(|(_,_,乨)|了[乨])}fn 儆(&self,j:&I,亇:亄,丐:乖,乃:&mut 乾)->C{if j.丛().is_some(){return
self.且(j);}match 亇{亄::仸=>{let 丨=侶(j,丐,乃,None,(None,None));丨.丠.unwrap_or_else(||self.且(j))}亄::佂|亄::俋=>{if 仒(j).is_some(){return 仢;}let mut 丸=件{丁:self.丁,么:false,丐,享:0,企:仳::default(),付:None,佰:倿(j),乔:None,份:(0,0),仃:K::new(),};let
丌=丸.体(j,&[],&[],true);丸.佪(&丌.丞,&[],C::MIN)}}}}fn 倒(丢:&[亜],丞:&I)->O<K<乹>>{丢.iter().find(|p|p.不.is_some()&&p.丞.儶(丞)).and_then(|p|p.不.clone())}fn 儯(丶:&[乹],丝:&mut
Vec<乹>)->M{let 乐:K<_> =丝.iter().map(|r|r.丆.clone()).collect();for 乕 in 丶{if 丝.iter().any(|r|r.丆==乕.丆){continue;}丝.push(乕.clone());}丝.sort_by_key(|乕|乕.伣);丝.truncate(傊);丝.iter().map(|r|&r.丆).ne(&乐)}fn
侵(j:&I,丐:乖,乃:&mut 乾)->佉{偄(j,丐,乃,None)}fn 偄(j:&I,丐:乖,乃:&mut 乾,乔:O<伖>,)->佉{let 偋=儀(j.乁());let 亁=(偠!=0&&倁(j.乁())&&仒(j).is_none()).then(||兄(j)).filter(|(_,並)|!並.is_empty());let
乎=亁.as_ref().map_or(j,|(丬,_)|丬);let 倱=(储!=0&&倁(j.乁())&&仒(乎).is_none()).then(||儹(乎)).filter(|(_,丄)|!丄.is_empty());let 乎=倱.as_ref().map_or(乎,|(丬,_)|丬);let
倐=(偋&&偺!=0&&仒(乎).is_none()).then(||儁(乎)).filter(|(_,並)|!並.is_empty());let 住=倐.as_ref().map_or(乎,|(丬,_)|丬);let mut 丨=侶(住,丐,乃,乔,(俆,偿));if let Some((_,並))=倐{丨.丆.splice(0..0,並);}if
let Some((_,丄))=倱{丨.丆.splice(0..0,丄);}if let Some((_,並))=亁{丨.丆.splice(0..0,並);}if 偋&&false{丨.丆=兗(j,&丨.丆);}丨}fn 侶(j:&I,丐:乖,乃:&mut 乾,乔:O<伖>,(乒,乧):(O<F>,O<但>),)->佉{let
丁=j.两();let mut 丨=佉::default();if j.丛().is_some(){return 丨;}if let Some(丆)=仒(j){丨.丆=丆;丨.丠=Some(仢);return 丨;}let 中=|于:乳|match(丐.乛,丐.丳){(Some(乛),Some(丳))=>Some(乛+(丳-乛).mul_f64(于)),_=>None,};if
偯.is_some_and(|丑|j.乁()>=丑){乃.丞();}if 乃.儩(j){let 丆=乃.丑(j,中(0.4));let 僑=丆.iter().any(|丕|{matches!(丕,L::事{..}|L::亩{..}|L::云{..})});let 亾=偭&&!僑&&j.乁()>=偮&&j.下(丁)>=偬;if!亾{丨.乃=true;丨.丆=丆;return
丨;}乃.丞();}let 亭=丐;let 丐=乧.filter(|乧|!乧.乀).map_or(丐,|乧|儇(丐,乧.于));let 中=|于:乳|match(丐.乛,丐.丳){(Some(乛),Some(丳))=>Some(乛+(丳-乛).mul_f64(于)),_=>None,};let mut
丸=件{丁,么:false,丐:乖{乛:中(偙),..丐},享:0,企:仳::default(),付:None,佰:倿(j),乔,份:(0,0),仃:{仃(j,丁)},};let mut 丝=K::new();let mut 丢:K<亜> =K::new();let mut 伝=K::new();let
mut 佚=false;let mut 京:K<丽> =K::new();let mut 乎=丸.乔.as_ref().filter(|g|g.乎).map(|g|丽::仉(g.丌.clone()));while 丨.侒<傃&&(丢.is_empty()||!丸.亁()){let 侳=match 乎.take(){Some(亝)=>丸.京(j,&亝,&丝),None=>None,};let
丌=if let Some(丌)=侳{丌}else if 佚{let Some(亝)=京.pop()else{break;};match 丸.京(j,&亝,&丝){Some(丌)=>丌,None=>continue,}}else{丸.体(j,&丝,&伝,true)};丨.侒+=1;let 倯=丢.iter().any(|p|p.丆==丌.丆);let
first=丌.first;let 值=丸.亁();let mut 丌=丌;let mut 候=false;if!值&&!倯{let 丶=倒(&丢,&丌.丞).unwrap_or_else(||丸.俠(&丌.丞));候=儯(&丶,&mut 丝);丌.不=Some(丶);}if!倯{丢.push(丌);}if
值{break;}if!候&&!佚{match first{Some(first)=>伝.push(first),None=>{佚=true;京=丸.付.clone().unwrap_or_default();京.retain(|a|!伝.contains(&亗(a.丆())));let 佯=丸.佯(j,j);let
亮=|a:&丽|{丸.企.get(&亗(a.丆())).copied().unwrap_or(C::MIN)};let mut 侬=false;if!侬{京.sort_by_key(亮);}}}}}let 僧=!丸.亁();丨.京=F::from(佚);丨.享=丸.享;丨.丝=丝.len();丨.丢=丢.len();let
侠=||丐.丳.is_some_and(|t|九::now()>=t);let mut 乌:K<O<C>> =vec![None;丢.len()];for 丈 in(0..丢.len()).rev(){if 丈+1<丢.len()&&侠(){break;}乌[丈]=Some(丸.伪(&丢[丈],&丝));}let
仫=|乌:&[O<C>]|{let mut 与:O<(C,F)> =None;for(丈,丠)in 乌.iter().enumerate().rev(){if let Some(丠)=*丠{if 与.is_none_or(|(乷,_)|丠>乷){与=Some((丠,丈));}}}与};let mut
与=仫(&乌);丸.丐.乛=丐.丳;while let Some((_,丈))=与{if 丢[丈].不.is_some()||侠(){break;}let 丶=倒(&丢,&丢[丈].丞).unwrap_or_else(||丸.俠(&丢[丈].丞));丢[丈].不=Some(丶);丨.修+=1;乌[丈]=Some(丸.伪(&丢[丈],&丝));与=仫(&乌);}if
let(Some((丮,仟)),Some((乷,丈)))=(傑,与){if!侠(){if let Some(丙)=丸.儙(&丢,&乌,&丝,(乷,丈),(丮,仟)){与=Some((乌[丙].unwrap_or(C::MIN),丙));}}}if let Some(乧)=乧.filter(|乧|!乧.乀||僧){let
乱=与.map(|(_,丈)|丈);let 任=丸.儈(&丢,&乌,&丝,(乱,乧),(亭,乃));if let Some(丈)=任{与=Some((乌[丈].unwrap_or(C::MIN),丈));}}else if let Some(亂)=乒{let 侳=九::now();for(丈,丠)in
乌.iter_mut().enumerate(){丠.get_or_insert_with(||丸.伪(&丢[丈],&丝));}与=仫(&乌);let 乱=与.map(|(_,丈)|丈);let 侔=丸.僠(&丢,&乌,&丝,(乱,亂),丐,乃);if let Some(丈)=侔{与=Some((乌[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乁(),丸.份.0,丸.份.1,J::from(侔.is_some()&&侔!=乱),侳.elapsed
().as_secs_f64()*1000.0);}丨.丠=与.map(|(丠,_)|丠);if let Some((_,丈))=与{丨.倾=丸.乔.as_ref().is_some_and(|g|!g.丌.is_empty()&&丢[丈].丆.starts_with(&g.丌));丨.伴=丸.乔.as_ref().map_or(0,|g|{g.伴.iter().filter(|p|p.iter().all(|c|丢[丈].丆.contains(c))).count()});let
mut 乙=j.clone();for&丕 in&丢[丈].丆{if 乙.乏(丕){丨.丆.push(丕);}}}丨}fn 儨(丐:&dyn Fn(九,Z)->乖,mut 乃:乾,侟:impl BufRead,佧:impl Write,)->Result<(),乥>{let mut 儴=俒::default();乬(侟,佧,|伃,亚,丑,乎|match
I::read(伃,亚,亓::佺,丑){Ok(j)=>{let 亟=乔(&j,&mut 儴);let 丨=match 亟{Some(乔)=>{偄(&j,丐(乎,丑),&mut 乃,Some(乔))}None=>侵(&j,丐(乎,丑),&mut 乃),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丑,丨.侒,丨.享,丨.丝,丨.修,丨.京,J::from(丨.倾),丨.伴,乎.elapsed());僅(&丨.丆)}Err(仦)=>{eprintln!("plan: cannot read the input: {}"
,仦);"WAIT".to_string()}},)}#[derive(Default)]struct 俒{共:BTreeMap<Z,F>,}struct 伖{丌:K<L>,儜:M,乎:M,伴:K<K<L>>,儛:K<(F,C,C)>,倦:C,}impl 伖{fn 佴(&self,j:&I,一:F)->C{if
self.倦==0{return 0;}let(为,东)=(j.丂(一),j.丂(1-一));let mut 乪=0;for&(q,且,伯)in&self.儛{乪+=if 为.三(q){且}else if 东.三(q){-且}else{伯};}self.倦*乪/4}}fn 乔(j:&I,丝:&mut
俒)->O<伖>{let 亀=j.乁();{return None;}}const 偻:F=8;enum 偗{兮,}struct 傻{一:F,d:[J;P],亖:G,伀:G,乺:偗,兰:M,下:C,}const 偕:乳=45.0;const 健:乳=800.0;const 俙:乳=1.0;const
傧:乳=0.6;fn 丐(乎:九,丑:Z)->乖{if let Some(予)=公("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乖{乛:None,丳:None,乒:None,予,};}let
侵=if 丑==1{俙.min(10.0)}else{俙};let 伍=(佶()*侵).min(100.0);let 儖=if 丑==1{健}else{偕};let 丫=Duration::from_secs_f64(儖/1000.0*伍);let 乒=俆.map(|_|{let 伍=佶().min(100.0);乎+Duration::from_secs_f64(偛/1000.0*伍)});乖{乛:Some(乎+丫.mul_f64(傧)),丳:Some(乎+丫),乒,予:Q::MAX,}}const
傘:F=9;const 傒:今=今{丘:3,両:1,下:1,丱:2,亖:2,伺:2,丷:6,仰:1,书:0,侌:false,义:備,};const 傝:Z=0;const 備:亊=亊::佽{亸:8};const 傗:J=J::MAX;const 傔:C=2;const 傷:仡=仡::俁;const 傕:C=18;const
傓:C=0;const 傖:F=32;fn 乃()->乾{儡(傖)}fn 儡(亂:F)->乾{let 亥=介::价{乬:傘,亂,丼:傒,佫:傝,};let 丵=傤.iter().map(|&乡|丰{佬:傗,亼:傔,佝:傕,佌:傓,..乡}).collect();乾::乂(亥,丵,丰::佊).兪(傷)}fn
main(){let 兆=io::stdin();let 兇=io::stdout();if let Err(仦)=儨(&丐,乃(),兆.lock(),兇.lock()){eprintln!("plan: {}",仦);std::process::exit(1);}}const 傸:&str="CG_TIME_SCALE";fn
佶()->乳{儤(公(傸).ok().as_deref())}fn 儤(且:O<&str>)->乳{且.and_then(|亚|亚.trim().parse::<乳>().ok()).filter(|伍|伍.is_finite()&&*伍>0.0).unwrap_or(1.0)}const _:()=assert!(偤==16);const
偤:F=16;const 偘:乳=0.4;const 傋:J=4;#[derive(Clone,Copy)]struct 会{书:G,俭:G,伭:G,}impl 会{fn 伲(j:&I)->会{let(a,伢)=倠(j,T[0]);let(b,佘)=倠(j,T[1]);let 乪=a[T[1]];let
儉=伢[T[1]];let mut 乤=会{书:G::U,俭:G::U,伭:G::U,};for q in j.map().世.iter(){if 伢[q]==J::MAX||佘[q]==J::MAX{continue;}if 伢[q].abs_diff(佘[q])<=1{乤.俭.丧(q);}if 伢[q].abs_diff(佘[q])<=傋{乤.伭.丧(q);}let
儝=伽::from(伢[q])+伽::from(佘[q])==伽::from(儉);if 乪>0.0&&儝&&q!=T[0]&&q!=T[1]&&a[q]*b[q]/乪>=偘{乤.书.丧(q);}}乤}fn 佤(&self)->G{self.书&self.伭}}fn 光(j:&I,兂:G)->[J;P]{let
世=j.map().世;let mut 万=[J::MAX;P];let mut 亙=兂&世;let mut 亟=亙;let mut 丟=0u8;while!亟.is_empty(){for q in 亟.iter(){万[q]=丟;}let 丅=(亟.丒()&世).专(亙);亙|=丅;亟=丅;丟=丟.saturating_add(1);}万}fn
倠(j:&I,丏:F)->([乳;P],[J;P]){let 乘=光(j,G::q(丏));let mut 义:K<F> =j.map().世.iter().filter(|&c|乘[c]!=J::MAX).collect();义.sort_by_key(|&c|乘[c]);let mut 丣=[0.0;P];丣[丏]=1.0;for
q in 义{if q==丏{continue;}let 乗=G::q(q).丒()&j.map().世;丣[q]=乗.iter().filter(|&n|乘[n]!=J::MAX&&乘[n]+1==乘[q]).map(|n|丣[n]).sum();}(丣,乘)}const Y:F=12;const
P:F=Y*Y;const 互:F=4*Y;const 亪:Q=(1<<互)-1;const 佀:Q=1|1<<12|1<<24|1<<36;const 佻:Q=佀<<11;const 俕:Q=(1<<Y)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Q;3]);impl
G{const U:G=G([0;3]);const 偐:G=G([亪;3]);#[inline]fn q(q:F)->G{let mut 也=G::U;也.丧(q);也}#[inline]fn 三(self,q:F)->M{(self.0[q/互]>>(q%互))&1!=0}#[inline]fn
丧(&mut self,q:F){self.0[q/互]|=1<<(q%互);}#[inline]fn clear(&mut self,q:F){self.0[q/互]&=!(1<<(q%互));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
仱(self)->[Q;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 专(self,丙:G)->G{G([self.0[0]&!丙.0[0],self.0[1]&!丙.0[1],self.0[2]&!丙.0[2],])}#[inline]fn
iter(self)->佹{佹{侣:self.0,中:0,}}#[inline]fn 佮(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俕)<<(互-Y)),(b>>Y)|((c&俕)<<(互-Y)),c>>Y,])}#[inline]fn 佭(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亪,((b<<Y)&亪)|(a>>(互-Y)),((c<<Y)&亪)|(b>>(互-Y)),])}#[inline]fn
倳(self)->G{let[a,b,c]=self.0;G([(a>>1)&!佻&亪,(b>>1)&!佻&亪,(c>>1)&!佻&亪,])}#[inline]fn 倴(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佀&亪,(b<<1)&!佀&亪,(c<<1)&!佀&亪,])}#[inline]fn
丒(self)->G{let l=self;l.佮()|l.佭()|l.倳()|l.倴()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丙:G)->G{G([self.0[0]&丙.0[0],self.0[1]&丙.0[1],self.0[2]&丙.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丙:G)->G{G([self.0[0]|丙.0[0],self.0[1]|丙.0[1],self.0[2]|丙.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丙:G){*self=*self|丙;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::偐.专(self)}}struct 佹{侣:[Q;3],中:F,}impl Iterator for 佹{type Item=F;#[inline]fn
next(&mut self)->O<F>{let l=self;while l.中<3{let 佢=l.侣[l.中];if 佢!=0{l.侣[l.中]=佢&(佢-1);return Some(l.中*互+佢.trailing_zeros()as F);}l.中+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{些{严:Z,x:J,y:J},事{七:J,x:J,y:J},亩{x:J,y:J},云{x:J,y:J},}impl L{fn 兕(&self)->乥{match*self{L::些{严,x,y}=>format!("MOVE {} {x} {y}",严),L::事{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亩{x,y}=>format!("BUILD MINE {x} {y}"),L::云{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
僅(丆:&[L])->乥{if 丆.is_empty(){return "WAIT".to_string();}let mut 丿=乥::with_capacity(16*丆.len());for(丈,丕)in 丆.iter().enumerate(){if 丈>0{丿.push(';');}丿.push_str(&丕.兕());}丿}#[derive(Clone,Copy,PartialEq,Default)]enum
亓{佋,兯,僂,#[default]佺,}impl 亓{fn 亢(self)->J{match self{亓::佋=>1,_=>3,}}fn 位(self)->M{matches!(self,亓::僂|亓::佺)}fn 伜(self)->M{self==亓::佺}}const 五:J=J::MAX;struct
亶{乲:G,世:G,丩:G,乓:Box<[J]>,丒:[[[J;4];P];2],}thread_local!{static 偾:RefCell<O<Arc<亶>>> =const{RefCell::new(None)};}impl 亶{fn 儾(乲:G,丩:G)->Arc<亶>{偾.with(|亿|{let
mut 亿=亿.borrow_mut();if let Some(伇)=亿.as_ref(){if 伇.乲==乲&&伇.丩==丩{return Arc::clone(伇);}}let 伇=Arc::new(亶::佑(乲,丩));*亿=Some(Arc::clone(&伇));伇})}fn 佑(乲:G,丩:G)->亶{let
世=!乲;const 傩:[[(亵,亵);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 丒=[[[五;4];P];2];for(一,个)in 傩.iter().enumerate(){for q in
世.iter(){let(x,y)=((q%Y)as 亵,(q/Y)as 亵);let mut 丣=0;for&(侕,侖)in 个{let(估,伱)=(x+侕,y+侖);if(0..Y as 亵).contains(&估)&&(0..Y as 亵).contains(&伱){let 丅=伱 as F*Y+估
as F;if 世.三(丅){丒[一][q][丣]=丅 as J;丣+=1;}}}}}let mut 乓=vec![五;P*P].into_boxed_slice();let mut 侫=[0u8;P];for 丏 in 世.iter(){let 仙=&mut 乓[丏*P..(丏+1)*P];仙[丏]=0;侫[0]=丏
as J;let(mut 供,mut 侴)=(0,1);while 供<侴{let q=侫[供]as F;供+=1;for&丅 in&丒[0][q]{if 丅!=五&&仙[丅 as F]==五{仙[丅 as F]=仙[q]+1;侫[侴]=丅;侴+=1;}}}}亶{乲,世,丩,乓,丒,}}#[inline]fn
乓(&self,丏:F,乜:F)->J{self.乓[丏*P+乜]}}const 傉:Z=100;const 亨:C=15;const 傽:[C;3]=[1,4,20];const T:[F;2]=[0,P-1];#[derive(Clone,Copy,PartialEq)]enum 乞{亅(F),佃,}enum
亃{侄,侃(F),佇(F),}#[derive(Clone)]struct I{map:Arc<亶>,串:亓,不:[G;2],丂:[G;2],为:G,乣:G,丄:[G;2],七:[G;3],亱:G,仝:[Z;P],下:[C;2],両:[C;2],两:F,乁:Z,仔:Z,丛:O<乞>,仩:M,}impl
I{fn 儶(&self,丙:&I)->M{let l=self;Arc::ptr_eq(&l.map,&丙.map)&&l.串==丙.串&&l.不==丙.不&&l.丂==丙.丂&&l.为==丙.为&&l.乣==丙.乣&&l.丄==丙.丄&&l.七==丙.七&&l.亱==丙.亱&&l.仝==丙.仝&&l.下==丙.下&&l.両==丙.両&&l.两==丙.两&&l.乁==丙.乁&&l.仔==丙.仔&&l.丛==丙.丛}}fn
僷(mut 临:G,不:G)->G{loop{let 丅=(临|临.丒())&不;if 丅==临{return 临;}临=丅;}}fn 儃(億:G,q:F)->M{const 傢:[(亵,亵);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
仄=Y as 亵;let(x,y)=((q%Y)as 亵,(q/Y)as 亵);let mut 伬=[false;8];for(侩,&(侕,侖))in 伬.iter_mut().zip(傢.iter()){let(估,伱)=(x+侕,y+侖);*侩=(0..仄).contains(&估)&&(0..仄).contains(&伱)&&億.三((伱*仄+估)as
F);}let Some(乎)=伬.iter().position(|&侩|!侩)else{return true;};let mut 倬=0;let mut 乚=false;let mut 佟=false;for 丟 in 1..=8{let 中=(乎+丟)%8;if 伬[中]{if!佟{佟=true;乚=false;}乚|=中%2==0;}else
if 佟{佟=false;倬+=F::from(乚);}}倬<=1}fn 倈(临:G,不:G,q:F)->G{let 乗=G::q(q).丒();if!(乗&临).is_empty()&&(乗&不).专(临).is_empty(){临|G::q(q)}else{僷(临,不)}}fn 井(不:G,伂:F)->G{if!不.三(伂){return
G::U;}let mut 临=G::q(伂);loop{let 丅=(临|临.丒())&不;if 丅==临{return 临;}临=丅;}}impl I{fn 两(&self)->F{self.两}fn 乁(&self)->Z{self.乁}fn 丛(&self)->O<乞>{self.丛}fn 串(&self)->亓{self.串}fn
伉(&self,一:F)->C{let l=self;let 丄=l.丄[一];l.下[一]+10*C::from((丄&l.七[0]).count())+20*C::from((丄&l.七[1]).count())+30*C::from((丄&l.七[2]).count())}fn 下(&self,一:F)->C{self.下[一]}fn
両(&self,一:F)->C{self.両[一]}fn 侻(&self,一:F)->F{self.丄[一].count()as F}fn map(&self)->&亶{&self.map}fn 业(&self,一:F)->G{self.不[一]}fn 丂(&self,一:F)->G{self.丂[一]}fn
丄(&self,一:F)->G{self.丄[一]}fn 仜(&self,q:F)->O<(Z,J)>{let l=self;(l.丄[0]|l.丄[1]).三(q).then(||(l.仝[q],l.侢(q)))}fn 亘(&self)->G{self.丄[self.两]&self.亱}fn 並(&self)->G{self.为}fn
乫(&self)->G{self.乣}fn 兞(&self,q:F)->O<J>{(q<P&&(self.丄[0]|self.丄[1]).三(q)).then(||self.侢(q))}fn 仅(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
充(&mut self,一:F){let l=self;if l.仩{debug_assert_eq!(l.丂,[井(l.不[0],T[0]),井(l.不[1],T[1])]);}else{l.丂=[井(l.不[0],T[0]),井(l.不[1],T[1])];l.仩=true;}let 僝=l.丄[一].专(l.丂[一]);l.侮(僝);l.俱();l.下[一]+=l.両[一];if
l.下[一]<0{l.下[一]=0;l.侮(l.丄[一]);}l.亱|=l.丄[一];}fn 俱(&mut self){for 一 in 0..2{self.俰(一);}}fn 俰(&mut self,一:F){let l=self;let 丂=l.丂[一];let 丄=丂&l.丄[一];let mut
両=C::from(丂.count())+4*C::from((丂&l.为).count());for(七,兠)in 傽.iter().enumerate(){両-=兠*C::from((丄&l.七[七]).count());}l.両[一]=両;}fn 伧(&mut self){let l=self;if
l.丛.is_some(){return;}if l.两==1{if l.乁>=傉{l.丛=Some(match l.伉(0).cmp(&l.伉(1)){侽=>乞::亅(0),侾=>乞::亅(1),侼=>乞::佃,});return;}l.乁+=1;}l.两=1-l.两;l.充(l.两);}fn 侪(&mut
self,丆:&[L]){let l=self;if l.丛.is_some(){return;}let 侘=l.仔;for&丕 in 丆{if l.僣(丕,侘){continue;}l.乏(丕);if l.丛.is_some(){return;}}l.伧();}fn 僣(&self,丕:L,侘:Z)->M{let
l=self;match 丕{L::些{严,x,y}=>{l.仺(x,y).is_none()||严>=侘||l.倂(l.两,严).is_none()}L::事{七,x,y}=>{l.仺(x,y).is_none()||七==0||七>l.串.亢()}L::亩{x,y}|L::云{x,y}=>{l.仺(x,y).is_none()}}}#[inline]fn
仺(&self,x:J,y:J)->O<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乲.三(y*Y+x)).then_some(y*Y+x)}fn 倂(&self,一:F,严:Z)->O<F>{self.丄[一].iter().find(|&q|self.仝[q]==严)}#[inline]fn
侢(&self,q:F)->J{if self.七[0].三(q){1}else if self.七[1].三(q){2}else{3}}fn 伞(&self,么:F)->G{let 乫=self.乣&self.不[么];let 丂=self.丂[么];乫|(丂&(丂&乫).丒())}fn 乿(&self,一:F,七:J)->G{let
l=self;debug_assert!((1..=3).contains(&七));let 么=1-一;let 丄=l.丄[0]|l.丄[1];let 伦=l.仏();let 兝=match 七{1 if l.串==亓::佋=>l.七[1]|l.七[2],1=>丄,2=>l.七[1]|l.七[2],_=>G::U,};let
乿=伦|l.不[么].专(兝);if 七<3{乿.专(l.伞(么))}else{乿}}fn 余(&self,一:F)->[G;3]{let l=self;let 么=1-一;let 丄=l.丄[0]|l.丄[1];let 伦=l.仏();let 东=l.不[么];let 仯=l.七[1]|l.七[2];let
兣=if l.串==亓::佋{仯}else{丄};let 伞=l.伞(么);let 代=[(伦|东.专(兣)).专(伞),(伦|东.专(仯)).专(伞),伦|东,];debug_assert!((1..=3u8).all(|七|代[F::from(七)-1]==l.乿(一,七)));代}fn 佒(&self,一:F,七:J,q:F)->M{let
l=self;let 么=1-一;let 個=l.丄[0].三(q)||l.丄[1].三(q);let 俫=if l.不[么].三(q){let 仯=l.七[1].三(q)||l.七[2].三(q);let 僋=match 七{1 if l.串==亓::佋=>!仯,1=>!個,2=>!仯,_=>true,};僋&&(七>=3||!l.像(么,q))}else{l.map.世.三(q)&&!個&&!l.为.三(q)&&!l.乣.三(q)&&q!=T[0]&&q!=T[1]};debug_assert_eq!(俫,l.乿(一,七).三(q));俫}fn
像(&self,么:F,q:F)->M{let l=self;let 伀=|中:F|l.乣.三(中)&&l.丂[么].三(中);l.乣.三(q)||(l.丂[么].三(q)&&l.map.丒[0][q].iter().take_while(|&&丅|丅!=五).any(|&丅|伀(F::from(丅))))}fn
仪(&self,一:F)->G{self.丂[一]|self.丂[一].丒()}fn 仏(&self)->G{let l=self;let 丄=l.丄[0]|l.丄[1];let 僼=G::q(T[0])|G::q(T[1]);l.map.世.专(丄|l.为|l.乣|僼)}fn 乏(&mut self,丕:L)->M{let
l=self;if l.丛.is_some(){return false;}let 一=l.两;let 从=match 丕{L::事{七,x,y}=>l.兘(一,七,x,y),L::些{严,x,y}=>l.儔(一,严,x,y),L::亩{x,y}=>l.佑(一,true,x,y),L::云{x,y}=>l.佑(一,false,x,y),};let
Some(从)=从 else{return false;};match 从{亃::侄=>{}亃::侃(q)if l.仩=>{l.丂[一]=倈(l.丂[一],l.不[一],q);}亃::佇(q)if l.仩=>{l.丂[一]=倈(l.丂[一],l.不[一],q);let 东=l.丂[1-一];l.丂[1-一]=if!东.三(q){东}else
if q!=T[1-一]&&儃(东,q){东.专(G::q(q))}else{井(l.不[1-一],T[1-一])};}亃::侃(_)=>l.丂[一]=井(l.不[一],T[一]),亃::佇(_)=>{l.丂=[井(l.不[0],T[0]),井(l.不[1],T[1])];}}debug_assert!(!l.仩||l.丂==[井(l.不[0],T[0]),井(l.不[1],T[1])]);if
matches!(从,亃::佇(_)){l.俱();}else{l.俰(一);}if!l.不[0].三(T[0]){l.丛=Some(乞::亅(1));}else if!l.不[1].三(T[1]){l.丛=Some(乞::亅(0));}true}fn 侮(&mut self,丘:G){let l=self;l.丄[0]=l.丄[0].专(丘);l.丄[1]=l.丄[1].专(丘);for
七 in&mut l.七{*七=七.专(丘);}l.亱=l.亱.专(丘);}fn 偂(&mut self,一:F,q:F)->亃{let l=self;l.侮(G::q(q));l.为.clear(q);l.乣.clear(q);let 么=1-一;if l.不[么].三(q){l.不[么].clear(q);l.不[一].丧(q);亃::佇(q)}else
if l.不[一].三(q){亃::侄}else{l.不[一].丧(q);亃::侃(q)}}fn 兘(&mut self,一:F,七:J,x:J,y:J)->O<亃>{let l=self;if 七==0||七>l.串.亢(){return None;}let q=l.仺(x,y)?;let 上=10*C::from(七);if
l.下[一]<上||!l.仪(一).三(q)||!l.佒(一,七,q){return None;}let 从=l.偂(一,q);l.倡(一,七,q,l.仔);l.仔=l.仔.saturating_add(1);l.下[一]-=上;Some(从)}fn 倡(&mut self,一:F,七:J,q:F,严:Z){self.丄[一].丧(q);self.七[F::from(七)-1].丧(q);self.仝[q]=严;}fn
儔(&mut self,一:F,严:Z,x:J,y:J)->O<亃>{let l=self;let 丗=l.仺(x,y)?;let 丏=l.倂(一,严)?;if!l.亱.三(丏){return None;}let 七=l.侢(丏);let 乗=l.map.丒[一][丏];if 乗.contains(&(丗
as J))&&!l.佒(一,七,丗){return None;}let mut 与=l.map.乓(丏,丗);let mut 伤=None;for&丅 in 乗.iter().take_while(|&&丅|丅!=五){let 丅=F::from(丅);let 乓=l.map.乓(丅,丗);if 乓<与&&l.佒(一,七,丅){与=乓;伤=Some(丅);}}let
伤=伤?;let 从=l.偂(一,伤);l.丄[一].clear(丏);l.七[F::from(七)-1].clear(丏);l.亱.clear(丏);l.倡(一,七,伤,严);Some(从)}fn 佑(&mut self,一:F,为:M,x:J,y:J)->O<亃>{let l=self;let 侉=if
为{l.串.位()}else{l.串.伜()};let q=l.仺(x,y)?;let 儞=l.map.丩.三(q);if!侉||l.下[一]<亨||儞!=为||!l.不[一].三(q)||!l.仪(一).三(q)||!l.仏().三(q){return None;}if 为{l.为.丧(q);}else{l.乣.丧(q);}l.下[一]-=亨;Some(亃::侄)}}const
傅:C=1000000000;const 使:C=0;const 傎:C=1;const 傹:C=2;impl I{fn read(伃:&str,丑:&str,串:亓,乁:Z,)->Result<I,乥>{let mut 丩=K::new();let mut 乆=伃.lines();let 丣=侓(&mut
乆,"mine spot count")?;for _ in 0..丣{let[x,y]=仁(伊(&mut 乆,"a mine spot")?,"a mine spot")?;丩.push((佖(x)?,佖(y)?));}俾(乆,"the initial input")?;let mut 乆=丑.lines();let
mut 侜=[0i64;4];for(且,乭)in 侜.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侨]=仁(伊(&mut 乆,乭)?,乭)?;if 侨.abs()>傅{return Err(format!("{}: {} is out of range",乭,侨));}*且=侨;}let
mut 乲=G::U;let mut 丘=[G::U;2];let mut 丂=[G::U;2];for y in 0..Y{let 仙=伊(&mut 乆,"a map row")?.trim();if 仙.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,仙));}for(x,伷)in
仙.bytes().enumerate(){let q=y*Y+x;match 伷{b'#'=>乲.丧(q),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let 乽=F::from(伷==b'X'||伷==b'x');丘[乽].丧(q);if 伷.is_ascii_uppercase(){丂[乽].丧(q);}}_=>{return
Err(format!("map row {y} has {:?} at {x}",伷 as char))}}}}let 僐=侓(&mut 乆,"building count")?;let mut 二=K::new();for _ in 0..僐{let 仁=仁(伊(&mut 乆,"a building")?,"a building")?;二.push(仁);}let
侻=侓(&mut 乆,"unit count")?;let mut 丄=K::new();for _ in 0..侻{let 仁=仁(伊(&mut 乆,"a unit")?,"a unit")?;丄.push(仁);}俾(乆,"the turn's input")?;let 倜=二.iter().find(|俧|俧[0]==0&&俧[1]==使).ok_or("the bot's own HQ is not among the buildings")?;let
倎=侎(倜[2],倜[3],乲)?;let 一=T.iter().position(|&伂|伂==倎).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倎))?;let mut 倵=G::U;for(x,y)in 丩{if
乲.三(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}倵.丧(y*Y+x);}let 侇=|乽:F|if 乽==0{一}else{1-一};let mut j=I{map:亶::儾(乲,倵),串,不:[G::U;2],丂:[G::U;2],为:G::U,乣:G::U,丄:[G::U;2],七:[G::U;3],亱:G::U,仝:[0;P],下:[0;2],両:[0;2],两:一,乁,仔:1,丛:None,仩:false,};for
乽 in 0..2{let 交=侇(乽);j.不[交]=丘[乽];j.丂[交]=丂[乽];j.下[交]=侜[2*乽];j.両[交]=侜[2*乽+1];}let mut 倛=G::U;for[交,亇,x,y]in 二{let 乽=倨(交)?;let q=侎(x,y,乲)?;if!丘[乽].三(q){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 倛.三(q){return Err(format!("two buildings at ({x}, {y})"));}倛.丧(q);match 亇{使 if q==T[侇(乽)]=>{}使=>{return
Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}傎=>j.为.丧(q),傹=>j.乣.丧(q),_=>return Err(format!("unknown building type {}",亇)),}}let mut 主=G::U;let
mut 佡=0u32;for[交,严,七,x,y]in 丄{let 乽=倨(交)?;let q=侎(x,y,乲)?;if!丘[乽].三(q){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if 主.三(q){return
Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 严=Z::try_from(严).map_err(|_|format!("unit id {} is out of range",严))?;if
主.iter().any(|丙|j.仝[丙]==严){return Err(format!("two units have id {}",严));}主.丧(q);j.丄[侇(乽)].丧(q);j.七[七 as F-1].丧(q);j.仝[q]=严;佡=佡.max(严);}if!主.is_empty(){j.仔=佡.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佡))?;}j.亱=j.丄[一];j.仩=j.丂==[井(j.不[0],T[0]),井(j.不[1],T[1])];Ok(j)}}fn
伊<'a>(乆:&mut Lines<'a>,乭:&str)->Result<&'a str,乥>{乆.next().ok_or_else(||format!("the text ends before {}",乭))}fn 俾(mut 乆:Lines<'_>,乭:&str)->Result<(),乥>{match
乆.find(|丿|!丿.trim().is_empty()){Some(丿)=>Err(format!("extra text after the end of {}: {:?}",乭,丿)),None=>Ok(()),}}fn 仁<const N:F>(丿:&str,乭:&str)->Result<[C;N],乥>{let
mut 仱=丿.split_whitespace();let mut 仞=[0i64;N];for 且 in&mut 仞{let 亴=仱.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乭,丿))?;*且=亴.parse().map_err(|_|format!("{}: {:?} is not an integer",乭,亴))?;}if
仱.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乭,丿));}Ok(仞)}fn 侓(乆:&mut Lines<'_>,乭:&str)->Result<F,乥>{let[丣]=仁(伊(乆,乭)?,乭)?;F::try_from(丣).ok().filter(|&丣|丣<=P).ok_or_else(||format!("{}: {} is out of range",乭,丣))}fn
佖(且:C)->Result<F,乥>{F::try_from(且).ok().filter(|&且|且<Y).ok_or_else(||format!("coordinate {} is off the map",且))}fn 侎(x:C,y:C,乲:G)->Result<F,乥>{let q=佖(y)?*Y+佖(x)?;if
乲.三(q){return Err(format!("({x}, {y}) is a void cell"));}Ok(q)}fn 倨(交:C)->Result<F,乥>{match 交{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",交)),}}const
偱:C=15;const 傐:C=6;const 俚:C=10;const 傣:J=3;const 傲:M=false;const 偶:C=0;const fn 佞(一:F)->F{if 一==0{1}else{P-2}}const fn 侸(乼:M,q:F)->F{if 乼{P-1-q}else{q}}fn
兒(乼:M,丘:G)->K<F>{let mut 万:K<F> =丘.iter().collect();if 乼{万.reverse();}万}#[derive(Clone,Copy)]struct 丰{乇:C,何:C,俴:J,侞:C,佝:C,倖:C,佬:J,俳:C,俲:C,佌:C,仿:C,伏:C,乍:C,伄:C,仛:C,亼:C,佲:M,佥:M,佞:C,}impl
丰{const fn 乼(&self,一:F)->M{if 一==1{self.佲}else{self.佥}}const 佊:丰=丰{乇:3,何:2,俴:12,侞:4,佝:偱,倖:傐,佬:傣,俳:2,俲:2,佌:0,仿:0,伏:0,乍:0,伄:0,仛:0,亼:0,佲:傲,佥:false,佞:偶,};const
fn 兩(self,仿:C,伏:C,乍:C)->丰{丰{仿,伏,乍,..self}}const fn 全(self,伄:C,仛:C)->丰{丰{伄,仛,..self}}}fn 似(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 乯(j:&I,丏:G)->[J;P]{let mut
乘=[J::MAX;P];let 世=j.map().世;let mut 习=丏&世;let mut 主=习;let mut d=0u8;while!习.is_empty(){for q in 习.iter(){乘[q]=d;}let 丅=(习.丒()&世).专(主);主|=丅;习=丅;d=d.saturating_add(1);}乘}fn
僲(j:&I)->J{let 乘=乯(j,j.业(0));j.业(1).iter().map(|q|乘[q]).min().unwrap_or(J::MAX)}struct 仌<'a>{乡:&'a 丰,丁:F,东:[J;P],伐:[J;P],乀:G,乚:G,丯:G,丩:G,丄:G,}impl 仌<'_>{fn
乂<'a>(j:&I,乡:&'a 丰)->仌<'a>{let 丁=j.两();let 为=乯(j,j.业(丁));let 东=乯(j,j.业(1-丁));let 伐=乯(j,G::q(T[1-丁]));let 乀=j.map().世.专(j.业(0)|j.业(1));let mut 乚=G::U;for
q in 乀.iter(){if 为[q]<=东[q]{乚.丧(q);}}仌{乡,丁,东,伐,乀,乚,丯:j.业(丁),丩:j.map().丩,丄:j.丄(丁),}}fn 且(&self,q:F)->C{let l=self;let p=l.乡;let 乇=C::from((G::q(q).丒()&l.乀).count());let
亸=p.俴;let 何=C::from(亸)-C::from(l.东[q].min(亸));let 伂=if p.侞>0{C::from(l.伐[q].min(30))/p.侞}else{0};let 不=C::from((G::q(q).丒()&l.丯).count());let 丿=if 不<=1{p.伏}else{0};let
乍=if l.丩.三(q){p.乍}else{0};let 乍=if q==佞(l.丁)&&l.丩.三(q){乍+p.佞}else{乍};let 佱=if 乇==0{p.伄}else{0};let 仛=p.仛*(22-C::from(l.伐[q].min(22)));let 亼=p.亼*C::from((G::q(q).丒()&l.丄).count());p.乇*乇+p.何*何-伂+p.仿*不-丿+乍-佱+仛-亼}fn
与(&self,丘:G)->O<F>{let 免=self.乡.乼(self.丁);丘.iter().max_by_key(|&q|(self.且(q),伕(侸(免,q))))}fn 侑(&mut self,q:F){let l=self;l.乀.clear(q);l.乚.clear(q);l.丯.丧(q);l.丄.丧(q);}}fn
伵(j:&mut I,丕:L,万:&mut Vec<L>)->M{let 俜=j.乏(丕);if 俜{万.push(丕);}俜}fn 丟(j:&mut I,丏:F,乜:F,万:&mut Vec<L>)->M{let Some((严,_))=j.仜(丏)else{return false;};let(x,y)=似(乜);伵(j,L::些{严,x,y},万)}fn
兟(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-俚}#[derive(Clone,Copy)]enum 乸{优,仈{並:J,丄:J},}fn 侹(j:&I,乡:&丰,仍:乸)->K<L>{let mut 乙=j.clone();let
mut 丑=仌::乂(j,乡);let mut 万=K::new();亣(&mut 乙,&mut 丑,&mut 万);match 仍{乸::优=>儫(&mut 乙,&mut 丑,&mut 万),乸::仈{並,丄}=>{僭(&mut 乙,&mut 丑,並,丄,&mut 万)}}万}fn 亣(j:&mut
I,丑:&mut 仌<'_>,万:&mut Vec<L>){let 丁=丑.丁;let mut 亾:K<F> =K::new();loop{let 举=j.乿(丁,1);let mut 仫:O<(Z,F)> =None;for 丏 in 兒(丑.乡.乼(丁),j.亘()){if 亾.contains(&丏){continue;}let
仂=(G::q(丏).丒()&丑.乀&举).count();if 仂==0{亾.push(丏);}else if 仫.is_none_or(|(n,_)|仂<n){仫=Some((仂,丏));}}let Some((_,丏))=仫 else{break;};丑.丄.clear(丏);match 丑.与(G::q(丏).丒()&丑.乀&举){Some(乜)if
丟(j,丏,乜,万)=>丑.侑(乜),_=>{丑.丄.丧(丏);亾.push(丏);}}}for 丏 in 亾{if!j.亘().三(丏){continue;}let 丗=[丑.乚,丑.乀].into_iter().find_map(|丘|{丘.iter().min_by_key(|&q|{(j.map().乓(丏,q),侸(丑.乡.乼(丁),q),)})});if
let Some(丗)=丗{丟(j,丏,丗,万);}}}fn 儫(j:&mut I,丑:&mut 仌<'_>,万:&mut Vec<L>){let 丁=丑.丁;let p=丑.乡;let h=(p.佝-C::from(j.乁())).max(p.倖);let 兓=(C::from(僲(j))-p.俳).max(0)/p.俲.max(1)+p.佌;loop{let
下=j.下(丁);let 丄=j.侻(丁)as C;let 仮=C::from(丑.乚.count());let q=丑.与(j.仪(丁)&丑.乀&j.乿(丁,1));let 偈=兟(h,(仮/(丄+1)).min(兓));let 俬=q.is_some()&&下>=俚&&偈>0;let 倗=4*h-亨;let
乍=倘(j,丑);let 僕=乍.is_some()&&下>=亨&&倗>0;if 僕&&(!俬||倗>=偈){let(x,y)=似(乍.unwrap_or_default());if 伵(j,L::亩{x,y},万){continue;}break;}let Some(q)=q.filter(|_|俬)else{break;};let(x,y)=似(q);if!伵(j,L::事{七:1,x,y},万){break;}丑.侑(q);}}fn
倘(j:&I,丑:&仌<'_>)->O<F>{let 丁=丑.丁;(j.map().丩&j.丂(丁)&j.仏()).iter().filter(|&乍|丑.东[乍]>丑.乡.佬).min_by_key(|&乍|{(j.map().乓(T[丁],乍),侸(丑.乡.乼(丁),乍),)})}fn 僭(j:&mut
I,丑:&mut 仌<'_>,並:J,丄:J,万:&mut Vec<L>,){let 丁=丑.丁;for _ in 0..並{let Some(乍)=倘(j,丑)else{break;};let(x,y)=似(乍);if!伵(j,L::亩{x,y},万){break;}}for _ in 0..丄{let
Some(q)=丑.与(j.仪(丁)&丑.乀&j.乿(丁,1))else{break;};let(x,y)=似(q);if!伵(j,L::事{七:1,x,y},万){break;}丑.侑(q);}}fn 亙(j:&I)->M{if j.丛().is_some(){return false;}let 丁=j.两();let
下=j.下(丁);let 丷=仵::乂(j,丁,true);j.业(1-丁).iter().any(|q|丷.上[q]<=下)}#[derive(Clone,Copy)]struct 乄{亏:J,仍:乸,}const 便:J=J::MAX;const 偖:[乸;8]=[乸::优,乸::仈{並:0,丄:0},乸::仈{並:0,丄:1},乸::仈{並:0,丄:2},乸::仈{並:0,丄:便,},乸::仈{並:1,丄:0},乸::仈{並:1,丄:1},乸::仈{並:1,丄:便,},];struct
俅<'a>{丵:&'a[丰],伮:丰,乩:乄,亽:O<九>,儺:伙,}impl 俅<'_>{fn 乡(&self,丟:乄)->&丰{&self.丵[F::from(丟.亏)%self.丵.len()]}fn 丆(&self,j:&I,丟:乄)->K<L>{侹(j,self.乡(丟),丟.仍)}}fn
侰(j:&I,丁:F)->Q{let mut hash:Q=0xcbf29ce484222325;let mut 侤=|亴:Q|hash=(hash^亴).wrapping_mul(0x0100000001b3);for(兎,也)in[j.业(丁),j.丄(丁),j.並()].into_iter().enumerate(){for
q in 也.iter(){侤(((兎 as Q)<<8)|q as Q);}侤(0xff);}侤(j.下(丁)as Q);hash}enum 介{价{乬:F,亂:F,丼:今,佫:Z,},}enum 仡{俓,俁,}struct 乾{亥:介,丵:K<丰>,伮:丰,丌:K<乄>,佛:K<Q>,伌:F,丢:Z,伹:仡,仕:M,}impl
乾{fn 乂(亥:介,丵:K<丰>,伮:丰)->乾{乾{亥,丵,伮,丌:K::new(),佛:K::new(),伌:0,丢:0,伹:仡::俓,仕:false,}}fn 兪(mut self,伹:仡)->乾{self.伹=伹;self}fn 儩(&mut self,j:&I)->M{let l=self;let
兀=matches!(l.亥,介::价{..});let 優=!兀&&l.丢>0&&l.伌>=l.佛.len();if!l.仕&&(優||亙(j)){l.仕=true;}!l.仕}fn 丞(&mut self){self.仕=true;}fn 丑(&mut self,j:&I,亽:O<九>)->K<L>{let
l=self;if l.丢==0&&matches!(l.亥,介::价{..}){let 丁=j.两();let 僆=match l.伹{仡::俓=>false,仡::俁=>丁==1,};if 僆{let 乼=儓(j,丁);for 乡 in l.丵.iter_mut(){if 丁==1{乡.佲=乼;}else{乡.佥=乼;}}}}let
俹=俅{丵:&l.丵,伮:l.伮,乩:乄{亏:0,仍:乸::优,},亽,儺:伙::停,};let 丁=j.两();let 償=l.佛.get(l.伌)==Some(&侰(j,丁));let 僬=matches!(l.亥,介::价{佫,..}if 佫>0&&j.乁()>=佫);if!償||僬{let first=l.丢==0;l.丌=match
l.亥{介::价{乬,亂,丼,..}=>{let 丼=&丼;let 乩=傡;let mut 个=丌(j,&l.丵,乩,乬,亂,亽,丼,);个.resize(乬,乩);个}};l.佛=match l.亥{介::价{..}=>允(j,&l.丵,&l.丌),};l.伌=0;l.丢+=1;}let 丟=l.丌.get(l.伌).copied().unwrap_or(俹.乩);l.伌+=1;俹.丆(j,丟)}}fn
允(j:&I,丵:&[丰],丌:&[乄])->K<Q>{let 丁=j.两();let mut 們=K::with_capacity(丌.len());let mut 亦=j.clone();for&丟 in 丌{if 亦.丛().is_some(){break;}們.push(侰(&亦,丁));亦=侈(&亦,&丆(&亦,丵,丟));}們}const
傺:C=3;struct 伙{乬:C,}impl 伙{const 停:伙=伙{乬:傺};}fn 个(j:&I,丏:G)->[J;P]{let 世=j.map().世;let mut 乘=[J::MAX;P];let mut 习=丏&世;let mut 主=习;let mut d=0u8;while!习.is_empty(){for
q in 习.iter(){乘[q]=d;}let 丅=(习.丒()&世).专(主);主|=丅;习=丅;d=d.saturating_add(1);}乘}fn 兢(j:&I,一:F)->C{let 丯=个(j,j.丂(一));let 东=个(j,j.丂(1-一));j.map().世.iter().map(|q|match
丯[q].cmp(&东[q]){_ if 丯[q]==J::MAX=>0,侾=>2,侼=>1,侽=>0,}).sum()}const 傤:[丰;27]=丵();const 傡:乄=乄{亏:16,仍:乸::优,};const fn 丵()->[丰;27]{let 仿=[0,2,4];let 伏=[0,3,6];let
仛=[0,1,2];let mut 万=[丰::佊;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 伄=if g>0||t>0{4}else{0};万[i]=丰::佊.兩(仿[g],伏[t],0).全(伄,仛[w]);i+=1;}万}#[derive(Default)]struct
侅{丘:C,両:C,下:C,亖:C,丱:C,伺:C,丷:C,仰:C,}#[derive(Clone,Copy)]struct 今{丘:C,両:C,下:C,丱:C,亖:C,伺:C,丷:C,仰:C,书:C,侌:M,义:亊,}#[derive(Clone,Copy,PartialEq)]enum 亊{俎,俄(佼),佽{亸:C},仠(仠),俀,}fn
兔(j:&I,一:F)->[J;P]{let 丯=乯(j,G::q(T[一]));let 东=乯(j,G::q(T[1-一]));let mut 亞=G::U;let mut 乚=G::U;for c in j.map().世.iter(){if 丯[c]==J::MAX||东[c]==J::MAX{continue;}if
丯[c]==东[c]{亞.丧(c);}if 丯[c]<=东[c]{乚.丧(c);}}let d=乯(j,亞);let mut 万=[J::MAX;P];for c in 乚.iter(){万[c]=d[c];}万}fn 僌(j:&I,一:F,亞:&[J;P])->C{let d=乯(j,j.丂(一));(0..P).filter(|&c|亞[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亞[c]){侾=>2,侼=>1,侽=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仠{傛,}impl 仠{fn 休(self,a:C,b:C,d:C)->C{let 们=(a-b).abs()/2;match self{仠::傛=>a.min(d/2),}}}fn
僰(j:&I,一:F,侗:仠)->[C;P]{let 丯=乯(j,G::q(T[一]));let 东=乯(j,G::q(T[1-一]));let d=C::from(丯[T[1-一]]);let mut 万=[0;P];for c in 0..P{if 丯[c]!=J::MAX&&东[c]!=J::MAX{万[c]=侗.休(C::from(丯[c]),C::from(东[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
佼{傳(C),}impl 佼{fn 休(self,们:C)->C{match self{佼::傳(乷)=>(乷-们).max(0).pow(2),}}}type 佅=[C;4];fn 儻(j:&I,一:F)->[C;P]{struct 俇{丂:G,伥:[伽;P],仓:[伽;P],仄:[C;P],丱:[C;P],併:伽,}fn
佷(d:&mut 俇,v:F){d.併+=1;d.伥[v]=d.併;d.仓[v]=d.併;d.仄[v]=1;for w in(G::q(v).丒()&d.丂).iter(){if d.伥[w]==0{佷(d,w);d.仄[v]+=d.仄[w];d.仓[v]=d.仓[v].min(d.仓[w]);if
d.仓[w]>=d.伥[v]{d.丱[v]+=d.仄[w];}}else{d.仓[v]=d.仓[v].min(d.伥[w]);}}}let mut d=俇{丂:j.丂(一),伥:[0;P],仓:[0;P],仄:[0;P],丱:[0;P],併:0,};let 买=T[一];if d.丂.三(买){佷(&mut
d,买);}d.丱[买]=0;d.丱}fn 儽(j:&I,一:F)->侅{let 丂=j.丂(一);let 丱=儻(j,一);let 伐=乯(j,G::q(T[1-一]));let mut 万=侅{丘:C::from(丂.count()),両:j.両(一),下:j.下(一),丷:C::MAX,仰:兢(j,一)/2,..侅::default()};for
q in 丂.iter(){if 丱[q]>0{万.亖+=1;万.丱=万.丱.max(丱[q]);}if q!=T[一]&&(G::q(q).丒()&丂).count()<=1{万.伺+=1;}万.丷=万.丷.min(C::from(伐[q]));}万}fn 兡(j:&I,一:F,丼:&今,伭:G)->C{let
伬=C::from((j.业(一)&伭).count());let s=儽(j,一);let o=丼;o.丘*s.丘+o.両*s.両+o.下*s.下-o.丱*s.丱-o.亖*s.亖-o.伺*s.伺-o.丷*s.丷.min(30)+o.仰*s.仰+o.书*伬}fn 佤(j:&I)->G{会::伲(j).佤()}fn
儐(j:&I)->G{let 丯=乯(j,G::q(T[0]));let 东=乯(j,G::q(T[1]));let mut 乺=G::U;for c in j.map().世.iter(){if 丯[c]!=J::MAX&&东[c]!=J::MAX&&丯[c].abs_diff(东[c])<=2{乺.丧(c);}}乺}fn
仭(j:&I)->[C;P]{let a=乯(j,G::q(T[0]));let b=乯(j,G::q(T[1]));let mut 万=[C::MAX;P];for c in 0..P{if a[c]!=J::MAX&&b[c]!=J::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
仹{书:G,乺:G,亏:[C;P],仭:[C;P],习:G,亞:[J;P],}impl 仹{fn 伲(j:&I,丼:&今)->仹{let 倓=matches!(丼.义,亊::俎);let mut 亏=[0;P];if let 亊::俄(僟)=丼.义{for(w,们)in 亏.iter_mut().zip(仭(j)){*w=if
们==C::MAX{0}else{僟.休(们)};}}if let 亊::仠(侗)=丼.义{亏=僰(j,j.两(),侗);}let(儲,习)=match 丼.义{亊::佽{..}=>{let r=仭(j);let mut f=G::U;for(c,&们)in r.iter().enumerate(){if
们==0{f.丧(c);}}(r,f)}_=>([C::MAX;P],G::U),};仹{亏,仭:儲,习,亞:if 丼.义==亊::俀{兔(j,j.两())}else{[J::MAX;P]},书:if 丼.书!=0||倓{会::伲(j).佤()}else{G::U},乺:if 倓{儐(j)}else{G::U},}}}fn
伅(j:&I,一:F,丼:&今,乤:仹)->佅{let 伎=兡(j,一,丼,乤.书);match 丼.义{亊::俄(_)|亊::仠(_)=>{let 丂=j.丂(一);let 兦:C=丂.iter().map(|c|乤.亏[c]).sum();[C::from(丂.count()),兦,伎,0]}亊::佽{亸}=>{let
丂=j.丂(一);let d=乯(j,丂);let 僯:C=乤.习.iter().map(|c|C::from(d[c]).min(亸)).sum();[C::from(丂.count()),-僯,伎,0]}亊::俀=>[C::from(j.丂(一).count()),僌(j,一,&乤.亞),伎,0,],亊::俎=>{let
业=j.业(一);let 书=C::from((业&乤.书).count());let 乺=C::from((业&乤.乺).count());match 丼.义{_=>[C::from(j.丂(一).count()),书,乺,伎],}}}}fn 侈(j:&I,丆:&[L])->I{let mut 丅=j.clone();丅.侪(丆);if
丅.丛().is_none(){丅.侪(&[]);}丅}fn 丆(j:&I,丵:&[丰],丟:乄)->K<L>{侹(j,&丵[F::from(丟.亏)%丵.len()],丟.仍,)}fn 倢(j:&I,丵:&[丰],丌:&[乄],乩:乄,乬:F,)->I{let mut 亦=j.clone();for
丑 in 0..乬{if 亦.丛().is_some(){break;}let 丟=丌.get(丑).copied().unwrap_or(乩);亦=侈(&亦,&丆(&亦,丵,丟));}亦}fn 先(j:&I,丵:&[丰],侌:M)->K<(乄,K<L>)>{let mut 万:K<(乄,K<L>)>
=K::new();for 亏 in 0..丵.len().min(F::from(J::MAX)){for&仍 in&偖{let 丟=乄{亏:亏 as J,仍,};let c=丆(j,丵,丟);if!万.iter().any(|(_,丙)|*丙==c){万.push((丟,c));}}}万}fn 僊(j:&I,丵:&[丰],乩:乄,乬:F,亂:F,亽:O<九>,丼:&今,)->K<乄>{let
丁=j.两();let 伳=||亽.is_some_and(|t|九::now()>=t);let 乤=仹::伲(j,丼);let 亳=|丌:&[乄]|伅(&倢(j,丵,丌,乩,乬),丁,丼,乤);let mut 与:(佅,K<乄>)=(亳(&[]),K::new());let mut 习:K<(I,K<乄>)>
=vec![(j.clone(),K::new())];for 僢 in 0..乬{let mut 亹:K<(佅,I,K<乄>)> =K::new();let mut 主:HashMap<Q,F> =HashMap::new();for(倚,丌)in&习{if 伳(){break;}for(丟,c)in
先(倚,丵,丼.侌){let 丅=侈(倚,&c);let mut 侐=丌.clone();侐.push(丟);let v=伅(&丅,丁,丼,乤);let 伅=侰(&丅,丁);match 主.get(&伅){Some(&中)if 亹[中].0>=v=>{}Some(&中)=>亹[中]=(v,丅,侐),None=>{主.insert(伅,亹.len());亹.push((v,丅,侐));}}}}if
亹.is_empty(){break;}亹.sort_by(|a,b|b.0 .cmp(&a.0));亹.truncate(亂);let 亿=僢+1==乬||伳();for(i,(_,_,丌))in 亹.iter().take(if 亿{亂}else{1}).enumerate(){if i>0&&伳(){break;}let
v=亳(丌);if v>与.0{与=(v,丌.clone());}}if 亿{break;}习=亹.into_iter().map(|(_,s,p)|(s,p)).collect();}与.1}fn 丌(j:&I,丵:&[丰],乩:乄,乬:F,儎:F,亽:O<九>,丼:&今,)->K<乄>{let 丁=j.两();let
乤=仹::伲(j,丼);let 亳=|丌:&[乄]|伅(&倢(j,丵,丌,乩,乬),丁,丼,乤);let mut 与:(佅,K<乄>)=(亳(&[]),K::new());let mut 亂=2;loop{let 丶=僊(j,丵,乩,乬,亂,亽,丼);let v=亳(&丶);if v>与.0{与=(v,丶);}let
伳=亽.is_some_and(|t|九::now()>=t);if 伳||(亽.is_none()&&亂>=儎){break;}亂*=2;}与.1}const 傫:Z=7;fn 倝(一:F,乼:M)->丰{丰{佬:J::MAX,亼:2,佝:18,佌:0,佲:乼&&一==1,佥:乼&&一==0,..丰::佊}}fn
倫(j:&I,丁:F,乼:M)->C{let mut j=j.clone();let 为=倝(丁,乼);let 东=倝(1-丁,false);loop{if j.丛().is_some()||j.乁()>=傫||亙(&j){break;}let 乡=if j.两()==丁{&为}else{&东};let
丆=侹(&j,乡,乸::优);j.侪(&丆);}let 丯=乯(&j,j.丂(丁));let 丙=乯(&j,j.丂(1-丁));let mut 侧=0;for c in j.map().世.iter(){match 丯[c].cmp(&丙[c]){侾=>侧+=1,侽=>侧-=1,侼=>{}}}侧}fn
儓(j:&I,丁:F)->M{倫(j,丁,true)>=倫(j,丁,false)}const 偰:F=4+12;fn 乬(侟:impl BufRead,mut 佧:impl Write,mut 侊:impl FnMut(&str,&str,Z,九)->乥,)->Result<(),乥>{let mut
乆=俏{倧:侟};let Some(first)=乆.丿()?else{return Ok(());};let mut 伃=format!("{first}\n");乆.take(丣(&first,"mine spot count")?,&mut 伃)?;let mut 丑=0;loop{let Some(first)=乆.丿()?else{return
Ok(());};let 乎=九::now();丑+=1;let mut 亚=format!("{first}\n");乆.take(偰-1,&mut 亚)?;for 乭 in["building count","unit count"]{let 丿=乆.倩()?;let n=丣(&丿,乭)?;亚.push_str(&丿);亚.push('\n');乆.take(n,&mut
亚)?;}let 侊=侊(&伃,&亚,丑,乎);writeln!(佧,"{}",侊).and_then(|()|佧.flush()).map_err(|仦|format!("turn {}: cannot write the answer: {}",丑,仦))?;}}struct 俏<R>{倧:R,}impl<R:BufRead>俏<R>{fn
丿(&mut self)->Result<O<乥>,乥>{let mut 丿=乥::new();match self.倧.read_line(&mut 丿){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(丿.trim_end_matches(['\r','\n']).to_string())),Err(仦)=>Err(format!("cannot read input: {}",仦)),}}fn
倩(&mut self)->Result<乥,乥>{self.丿()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亚:&mut String)->Result<(),乥>{for
_ in 0..n{亚.push_str(&self.倩()?);亚.push('\n');}Ok(())}}fn 丣(丿:&str,乭:&str)->Result<F,乥>{match 丿.trim().parse::<F>(){Ok(n)if n<=傄=>Ok(n),_=>Err(format!("bad {} {:?}",乭,丿)),}}const
傄:F=144;const 債:C=3;const 偹:C=2;const 傈:F=16;fn 儧(j:&I,万:&mut Vec<L>){let 一=j.两();let mut 亥=俔{s:j.clone(),一,乊:1-一,丗:T[1-一],作:T[一],丑:j.乁(),万,};亥.伶();}struct
俔<'a>{s:I,一:F,乊:F,丗:F,作:F,丑:Z,万:&'a mut Vec<L>,}fn 佸(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 侥(严:Z,q:F)->L{let(x,y)=佸(q);L::些{严,x,y}}fn 偆(七:J,q:F)->L{let(x,y)=佸(q);L::事{七,x,y}}impl
俔<'_>{fn 伶(&mut self){let l=self;if l.仒(){return;}l.亣();if l.仒(){return;}l.二();l.党();}fn 乘(&self,丏:F,乜:F)->C{C::from(self.s.map().乓(丏,乜))}fn 乏(&mut self,丕:L)->M{let
乵=self.s.乏(丕);if 乵{self.万.push(丕);}乵}fn 伒(&self,丹:&I)->M{丹.丛()==Some(乞::亅(self.一))}fn 仒(&mut self)->M{let l=self;if l.s.丛().is_some(){return false;}for
q in l.s.亘().iter(){if l.乘(q,l.丗)!=1{continue;}let Some((严,_))=l.s.仜(q)else{continue;};let 丕=侥(严,l.丗);let mut 丹=l.s.clone();if 丹.乏(丕)&&l.伒(&丹){return l.乏(丕);}}let
Some(乑)=l.僖()else{return false;};let mut 丹=l.s.clone();if!乑.iter().all(|&丕|丹.乏(丕))||!l.伒(&丹){return false;}for 丕 in 乑{l.乏(丕);}true}fn 僖(&self)->O<K<L>>{if
self.儣(){debug_assert!(self.倰().is_none());return None;}self.倰()}fn 儣(&self)->M{let l=self;let 下=l.s.下(l.一);let mut 丮=l.s.丂(l.一);let mut 个=0;while!丮.三(l.丗){个+=1;let
倉=丮|丮.丒();if 10*个>下||倉==丮{return true;}丮=倉;}false}fn 倰(&self)->O<K<L>>{let l=self;const 俊:C=C::MAX;let 乻=l.s.串().亢();let 举:K<G> =(1..=乻).map(|七|l.s.乿(l.一,七)).collect();let
伩=|q:F|{举.iter().position(|也|也.三(q)).map(|丈|(丈 as J+1,10*(丈 as C+1)))};let 丂=l.s.丂(l.一);let mut 上=[俊;P];let mut 乐=[F::MAX;P];let mut 乵=[false;P];for q
in 丂.iter(){上[q]=0;}loop{let mut 丅:O<F> =None;for q in 0..P{if!乵[q]&&上[q]<俊&&丅.is_none_or(|n|上[q]<上[n]){丅=Some(q);}}let Some(q)=丅 else{break;};if 上[q]>l.s.下(l.一){break;}乵[q]=true;if
q==l.丗{break;}for&乗 in&l.s.map().丒[0][q]{if 乗==五{break;}let 乗=F::from(乗);if 乵[乗]||丂.三(乗){continue;}let Some((_,他))=伩(乗)else{continue;};if 上[q]+他<上[乗]{上[乗]=上[q]+他;乐[乗]=q;}}}if
上[l.丗]>l.s.下(l.一){return None;}let mut 乑=K::new();let mut q=l.丗;while!丂.三(q){let(七,_)=伩(q)?;乑.push(偆(七,q));q=乐[q];}乑.reverse();Some(乑)}fn 亮(&self,丬:&I)->C{let(丁,仚)=(self.一,self.乊);let
乐=&self.s;let 丣=|也:G|C::from(也.count());let 不=丣(丬.业(丁))-丣(乐.业(丁));let 佳=丣(乐.业(仚))-丣(丬.业(仚));let 儋=丣(乐.丂(仚))-丣(丬.丂(仚));let 你=乐.伉(仚)-丬.伉(仚);let 並=丣(乐.並()&乐.业(仚))-丣(丬.並()&丬.业(仚));12*不+20*佳+8*(儋-佳).max(0)+5*你+25*並}fn
倶(&self,q:F)->C{let l=self;let 乍=l.s.map().丩.三(q);if 乍&&l.s.串().位()&&!l.s.业(l.一).三(q){20}else{0}}fn 俿(&self,丐:C)->M{let l=self;l.s.丄(l.乊).iter().any(|q|l.乘(q,l.作)<=丐)}fn
亣(&mut self){let l=self;let mut 丄:K<(C,F)> =l.s.亘().iter().map(|q|(l.乘(q,l.丗),q)).collect();丄.sort_unstable();for(仑,q)in 丄{if l.s.丛().is_some(){return;}let
Some((严,七))=l.s.仜(q)else{continue;};let 举=l.s.乿(l.一,七);let 乗=l.s.map().丒[l.一][q];let mut 与:O<(C,F)> =None;for&丅 in 乗.iter().take_while(|&&丅|丅!=五){let 丅=F::from(丅);if!举.三(丅){continue;}let
mut 丹=l.s.clone();if!丹.乏(侥(严,丅)){continue;}let 且=if l.伒(&丹){100000}else{l.亮(&丹)+10*(仑-l.乘(丅,l.丗))+l.倶(丅)};if 与.is_none_or(|(乷,_)|且>乷){与=Some((且,丅));}}if
let Some((且,丅))=与{if 且>0{l.乏(侥(严,丅));}}}}fn 二(&mut self){let l=self;if l.s.丛().is_some(){return;}if l.俿(債){l.兖();}else{l.並();}}fn 兖(&mut self){let l=self;if!l.s.串().伜()||l.s.下(l.一)<亨{return;}let
乗=l.s.map().丒[l.一][l.作];let 丘:K<F> =乗.iter().take_while(|&&q|q!=五).map(|&q|F::from(q)).collect();let 为=l.s.业(l.一);if 丘.iter().any(|&q|为.三(q)&&l.s.乫().三(q)){return;}for
q in 丘{let(x,y)=佸(q);if l.乏(L::云{x,y}){return;}}}fn 並(&mut self){let l=self;if!l.s.串().位(){return;}while l.s.下(l.一)>=亨{let 乀=l.s.map().丩&l.s.业(l.一)&l.s.丂(l.一)&l.s.仏();let
Some(q)=乀.iter().min_by_key(|&q|(l.乘(q,l.作),q))else{return;};let(x,y)=佸(q);if!l.乏(L::亩{x,y}){return;}}}fn 党(&mut self){let l=self;let 倪=if l.丑<=3{0}else{5};for
_ in 0..傈{if l.s.丛().is_some(){return;}let 下=l.s.下(l.一);if 下<10{return;}let 僿=l.俿(偹);let 丮=l.s.仪(l.一);let mut 与:O<(C,L)> =None;let mut 侲:O<(C,L)> =None;let
mut 俤=G::U;for 七 in 1..=l.s.串().亢(){let 举=l.s.乿(l.一,七);let 仂=(丮&举).专(俤);俤=举;let 他=10*C::from(七);if 他>下{continue;}for q in 仂.iter(){let 丕=偆(七,q);let mut
丹=l.s.clone();if!丹.乏(丕){continue;}let 之=丹.下(l.一);let 両=丹.両(l.一);let 你=l.s.伉(l.乊)-丹.伉(l.乊);let 僃=if 你>0&&僿{之+両>=0}else{両>=0&&(之>=倪||你>0)};if!僃{continue;}let
亮=l.亮(&丹);let 且=亮+l.倶(q)-6*l.乘(q,l.丗)-10*(C::from(七)-1);if 亮>0{if 与.is_none_or(|(乷,_)|且>乷){与=Some((且,丕));}}else if 両>=3&&之>=倪+10&&七==1{if 侲.is_none_or(|(乷,_)|且>乷){侲=Some((且,丕));}}}}let
Some((_,丕))=与.or(侲)else{return;};if!l.乏(丕){return;}}}}fn 僶(j:&I,万:&mut Vec<L>){万.clear();儧(j,万);}const 乴:C=C::MAX;const 傇:F=8;struct 仵{上:[C;P],乐:[J;P],}fn
佗(j:&I,一:F,亣:M,丗:F)->C{俵(j,一,争(j,一,亣),丗)}fn 俵(j:&I,一:F,争:G,丗:F)->C{let mut 上=乴;伫(j,一,争,|丟,乂|{if 乂.三(丗){上=10*丟 as C;}上!=乴});上}fn 俶(j:&I,一:F,争:G,丗:F,丐:C,)->C{let
mut 上=乴;伫(j,一,争,|丟,乂|{if 10*丟 as C>丐{return true;}if 乂.三(丗){上=10*丟 as C;}上!=乴});上}fn 儬(j:&I,一:F,争:G,丫:C,丗:F,丐:C,)->(G,C){let mut 亙=G::U;let mut 上=乴;伫(j,一,争,|丟,乂|{let
中=10*丟 as C;if 中>丫&&(中>丐||上!=乴){return true;}if 中<=丫{亙|=乂;}if 中<=丐&&上==乴&&乂.三(丗){上=中;}上!=乴&&中+10>丫});(亙.专(j.丂(一)),上)}fn 僗(j:&I,一:F,亣:M,丗:F,丐:C,)->C{俶(j,一,争(j,一,亣),丗,丐)}fn
儭(j:&I,一:F,争:G,丫:C)->G{let mut 亙=G::U;伫(j,一,争,|丟,乂|{if 10*丟 as C>丫{return true;}亙|=乂;false});亙.专(j.丂(一))}fn 僙(j:&I,一:F,争:G)->[C;P]{let mut 以=[乴;P];伫(j,一,争,|丟,乂|{for
q in 乂.iter(){以[q]=10*丟 as C;}false});以}fn 争(j:&I,一:F,亣:M)->G{if 亣&&一==j.两(){j.亘()}else{G::U}}fn 伫(j:&I,一:F,争:G,mut 佷:impl FnMut(F,G)->M,){let 乻=j.串().亢();let
mut 伩=[G::U;3];let mut 乿=[G::U;3];let mut 主=G::U;let 伡=j.余(一);for 七 in 1..=乻{let 也=伡[F::from(七)-1];乿[F::from(七)-1]=也;伩[F::from(七)-1]=也.专(主);主|=也;}let mut
乇=[j.丂(一),G::U,G::U,G::U];let 儕=争&j.丄(一);for 七 in 1..=乻{let 児=儕&j.仅(七);乇[0]|=児.丒()&乿[F::from(七)-1];}let mut 乵=G::U;for 丟 in 0..{let 乂=乇[丟%4].专(乵);乇[丟%4]=G::U;if
佷(丟,乂){return;}乵|=乂;let 丅=乂.丒().专(乵);for(僄,丘)in 伩.iter().enumerate(){乇[(丟+僄+1)%4]|=丅&*丘;}if 乇.iter().all(|也|也.专(乵).is_empty()){break;}}}impl 仵{fn 乂(j:&I,一:F,亣:M)->仵{let
乻=F::from(j.串().亢());let mut 举=[G::U;3];let 伡=j.余(一);举[..乻].copy_from_slice(&伡[..乻]);let 丂=j.丂(一);let 丒=&j.map().丒[0];let mut 上=[乴;P];let mut 乐=[五;P];let
mut 乇=[0u8;P];let mut 丣=0;let mut 倲=G::U;for q in 丂.iter(){上[q]=0;乇[丣]=q as J;丣+=1;}if 亣&&一==j.两(){for 丏 in j.亘().iter(){let Some(七)=j.兞(丏)else{continue;};let
个=G::q(丏).丒()&举[F::from(七)-1];for q in 个.iter(){if 上[q]!=0{上[q]=0;乇[丣]=q as J;丣+=1;}}}}while 丣>0{let mut 与=0;for 丈 in 1..丣{let(a,b)=(F::from(乇[丈]),F::from(乇[与]));if(上[a],a)<(上[b],b){与=丈;}}let
q=F::from(乇[与]);丣-=1;乇[与]=乇[丣];倲.丧(q);for&丅 in&丒[q]{if 丅==五{break;}let 丅=F::from(丅);if 倲.三(丅)||丂.三(丅){continue;}let Some(七)=举[..乻].iter().position(|也|也.三(丅))else{continue;};let
偅=上[q]+10*(七 as C+1);if 偅<上[丅]{if 上[丅]==乴{乇[丣]=丅 as J;丣+=1;}上[丅]=偅;乐[丅]=q as J;}}}仵{上,乐}}fn path(&self,丗:F)->K<F>{let mut path=K::new();if 丗>=P||self.上[丗]==乴{return
path;}let mut q=丗;while self.乐[q]!=五{path.push(q);q=F::from(self.乐[q]);}path.reverse();path}}struct 佁{丆:K<L>,上:C,}fn 儍(j:&I,一:F,q:F)->O<J>{(1..=j.串().亢()).find(|&七|j.佒(一,七,q))}fn
儱(乙:&mut I,丁:F,仐:F,丫:C,丆:&mut Vec<L>,亁:&mut i64,)->M{loop{if 乙.丛()==Some(乞::亅(丁)){return true;}if 乙.业(丁).三(仐)&&乙.丂(丁).三(仐){return true;}let 丷=仵::乂(乙,丁,false);let
上=丷.上[仐];if 上==乴||*亁+上>丫{return false;}let Some(&q)=丷.path(仐).first()else{return false;};let Some(七)=儍(乙,丁,q)else{return false;};let 丕=L::事{七,x:(q%Y)as
J,y:(q/Y)as J,};if!乙.乏(丕){return false;}*亁+=10*C::from(七);丆.push(丕);}}fn 信(j:&I,丁:F,僵:&[F],丫:C)->O<佁>{let mut 乙=j.clone();let mut 丆=K::new();let mut 亁=0;for&仐
in 僵{if!儱(&mut 乙,丁,仐,丫,&mut 丆,&mut 亁){return None;}}(亁<=丫).then_some(佁{丆,上:亁,})}fn 兛(j:&I,丁:F,丗:F)->C{let 世=j.map().世;let 业=j.业(丁)&世;let 佔=|mut 久:G|loop{let
丅=久|(久.丒()&业);if 丅==久{return 久;}久=丅;};let mut 久=佔(j.丂(丁));let mut 个=0;while!久.三(丗){let 乂=久.丒().专(久)&世;if 乂.is_empty(){return C::MAX/20;}久=佔(久|乂);个+=1;}个}fn
侏(j:&I,丗:F,丫:C)->O<佁>{if 丫<0||j.丛().is_some()||丗>=P||j.map().乲.三(丗){return None;}let 丁=j.两();if j.业(丁).三(丗)&&j.丂(丁).三(丗){return Some(佁{丆:K::new(),上:0,});}if
10*兛(j,丁,丗)>丫{return None;}let mut 与=信(j,丁,&[丗],丫);let first=仵::乂(j,丁,false);let mut 乫:K<F> =(j.乫()&j.业(1-丁)).iter().filter(|&乣|乣!=丗&&first.上[乣]!=乴).collect();乫.sort_by_key(|&乣|(j.map().乓(乣,丗),乣));乫.truncate(傇);for
乣 in 乫{if let Some(乑)=信(j,丁,&[乣,丗],丫){if 与.as_ref().is_none_or(|乷|乑.上<乷.上){与=Some(乑);}}}与}const 傆:F=20000;#[derive(Clone)]struct 仲{丆:K<L>,上:C,丘:C,丄:C,二:C,両:C,丠:C,}#[derive(Default)]struct
佾(Q);impl std::hash::Hasher for 佾{fn finish(&self)->Q{self.0^(self.0>>29)}fn write(&mut self,僓:&[J]){for&僒 in 僓{self.write_u64(Q::from(僒));}}fn write_u64(&mut
self,亴:Q){self.0=(self.0 .rotate_left(5)^亴).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,亴:F){self.write_u64(亴 as Q);}}struct 侀{丘:C,丄:C,二:C,}fn
倍(j:&I,一:F)->侀{let 丂=j.丂(一);let 丄=j.丄(一)&丂;let 且=侺(j,丄);侀{丘:C::from(丂.count()),丄:且,二:C::from(((j.並()|j.乫())&丂).count()),}}struct 俗{丁:F,伓:G,乐:侀,両:C,亡:F,丫:C,伋:F,path:K<L>,丶:K<仲>,index:HashMap<众,F,BuildHasherDefault<佾>>,}type
众=[Q;3];fn 內(mut 亯:众,q:F)->众{亯[q/64]|=1<<(q%64);亯}impl 俗{fn 俼(&mut self,乙:&I,亿:O<F>,佳:众,上:C,)->M{let l=self;let 丁=l.丁;let 仂=match 亿{None=>乙.仪(丁),Some(q)=>G::q(q).丒(),}&l.伓;let
仂=仂.专(乙.业(丁));let mut 举=[G::U;3];let 乻=F::from(乙.串().亢());举[..乻].copy_from_slice(&乙.余(丁)[..乻]);for q in 仂.iter(){let 乻=F::from(乙.串().亢());let Some(丈)=举[..乻].iter().position(|也|也.三(q))else{continue;};let
七=丈 as J+1;let 他=10*C::from(七);if 上+他>l.丫{continue;}if l.伋>=傆{return false;}l.伋+=1;let mut 丅=乙.clone();let 丕=L::事{七,x:(q%Y)as J,y:(q/Y)as J,};if!丅.乏(丕){continue;}l.path.push(丕);let
丧=內(佳,q);l.儮(&丅,丧,上+他);let 僡=l.path.len()<l.亡&&丅.丛().is_none();let 僳=!僡||l.俼(&丅,Some(q),丧,上+他);l.path.pop();if!僳{return false;}}true}fn 儮(&mut self,丬:&I,丧:众,上:C){let
l=self;let 亲=1-l.丁;let 亀=倍(丬,亲);let 丘=l.乐.丘-亀.丘;let 丄=l.乐.丄-亀.丄;if 丘<=0&&丄<=0{return;}let 二=l.乐.二-亀.二;let 両=丬.両(l.丁)-l.両;let 八=丬.丛()==Some(乞::亅(l.丁));let
丠=if 八{C::MAX/2}else{3*丘+丄+10*二+2*両-上};if let Some(&中)=l.index.get(&丧){if 上>=l.丶[中].上{return;}}let 丱=仲{丆:l.path.clone(),上,丘,丄,二,両,丠,};match l.index.get(&丧){Some(&中)=>l.丶[中]=丱,None=>{l.index.insert(丧,l.丶.len());l.丶.push(丱);}}}}fn
僚(j:&I,亡:F,丫:C,丐:F)->K<仲>{丸(j,亡,丫,丐).0}fn 丸(j:&I,亡:F,丫:C,丐:F)->(K<仲>,F){if j.丛().is_some()||亡==0||丐==0{return(K::new(),0);}let 丁=j.两();let 亲=1-丁;let mut
伶=俗{丁,伓:j.业(亲)|j.业(亲).丒(),乐:倍(j,亲),両:j.両(丁),亡,丫,伋:0,path:K::new(),丶:K::new(),index:HashMap::default(),};伶.俼(j,None,[0;3],0);let 伋=伶.伋;let mut 丶=伶.丶;丶.sort_by(|a,b|b.丠.cmp(&a.丠).then(a.上.cmp(&b.上)));丶.truncate(丐);(丶,伋)}const
仢:C=1000000;const 侂:C=200;fn 侱(j:&I,一:F)->[C;5]{let 丂=j.丂(一);let 丄=侺(j,j.丄(一)&丂);[j.下(一),3*j.両(一),4*C::from(丂.count()),丄,10*C::from((j.乫()&丂).count()),]}fn
侺(j:&I,丘:G)->C{(1..=3u8).map(|七|{10*C::from(七)*C::from((丘&j.仅(七)).count())}).sum()}fn 乚(j:&I,一:F)->C{侱(j,一).iter().sum()}fn 倕(j:&I,一:F,乶:G)->C{let 丐=j.下(一)+j.両(一)+侂;倄(j,一,俶(j,一,乶,T[1-一],丐),)}fn
倔(j:&I,一:F,乶:G)->(C,G){let 丫=j.下(一)+j.両(一);let(丷,上)=儬(j,一,乶,丫,T[1-一],丫+侂,);(倄(j,一,上),丷)}fn 倄(j:&I,一:F,上:C)->C{if 上==乴{return C::MIN;}j.下(一)+j.両(一)-上}fn
佩(伈:C)->C{伈.clamp(-侂,0)}fn 僫(j:&I,一:F,乶:[G;2],)->(C,[C;2]){let 丙=1-一;倀(j,一,||{[倕(j,一,乶[0]),倕(j,丙,乶[1]),]})}fn 儏(j:&I,一:F,丗:F)->M{let 不=j.业(一);let 下=j.下(一)+C::from(不.count())+4*C::from((不&j.並()).count());let
个=下.max(0)/10;let 令=令(丗);if 个+1>=令.len()as C{return true;}let 个=个 as F;!(不&令[个]).is_empty()||!(j.丄(一)&令[个+1]).is_empty()}fn 令(丗:F)->&'static[G;2*Y-1]{static
偑:六<[[G;2*Y-1];2]> =六::new();let 代=偑.get_or_init(||{let mut 万=[[G::U;2*Y-1];2];for(一,令)in 万.iter_mut().enumerate(){let(僽,僾)=(T[一]%Y,T[一]/Y);for q in 0..P{let
d=(q%Y).abs_diff(僽)+(q/Y).abs_diff(僾);for 僉 in 令.iter_mut().skip(d){僉.丧(q);}}}万});&代[F::from(丗!=T[0])]}fn 倀(j:&I,一:F,亰:impl FnOnce()->[C;2],)->(C,[C;2]){let
丙=1-一;match j.丛(){Some(乞::亅(伻))=>{return(if 伻==一{仢}else{-仢},[0,0])}Some(乞::佃)=>return(0,[0,0]),None=>{}}let mut 丠=乚(j,一)-乚(j,丙);if 一==j.两()&&儏(j,丙,T[一]){let
mut 丅=j.clone();丅.伧();if 丅.丛().is_none()&&僗(&丅,丙,true,T[一],丅.下(丙))!=乴{丠-=仢/2;}}let 亰=亰();(丠+佩(亰[0])-佩(亰[1]),亰)}
