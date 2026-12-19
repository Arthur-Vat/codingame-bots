// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 佁=u16;type Z=u32;type P=u64;type 优=u128;type 亼=i32;type C=i64;type 乶=f64;type M=bool;type 乤=String;type 乜=Instant;type K<T>=Vec<T>;type
O<T>=Option<T>;use std::cell::RefCell as 仴;use std::cmp::Ordering::Equal as 俊;use std::cmp::Ordering::Greater as 俋;use std::cmp::Ordering::Less as 俌;use
std::cmp::Reverse as 伙;use std::env::var as 冗;use std::sync::OnceLock as 冘;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const
傖:M=true;fn 儢(j:&I,q:F,似:C,临:G,乓:C)->M{let 丂=j.丠();let 乆=1-丂;let 倨=傖&&乓<=j.三(乆)+2*j.丢(乆).max(0);let 众=G::q(q)|G::q(q).专();if!倨&&(众&临).is_empty(){return
false;}let(x,y)=井(q);let mut 丬=j.clone();if!丬.乒(L::亖{x,y}){return false;}if 促(&丬,丂)<似{return true;}倨&&佚(&丬,乆,false,U[丂])>乓}const 傿:J=2;const 僐:J=1;const
傅:J=2;const 偼:M=false;fn 偘(j:&I,乆:F)->[C;Q]{僿(j,乆,乷(j,乆))}fn 倍(丨:G,仨:&[C;Q])->G{let 仆=丨.iter().map(|q|仨[q]).max();let mut 丐=G::T;for q in 丨.iter(){if Some(仨[q])==仆{丐.严(q);}}丐}fn
億(j:&I,丂:F,儴:G,q:F)->M{let 伲=!j.丗(丂).test(q)&&!j.丗(1-丂).test(q);伲&&(G::q(q).专()&儴.丒(j.丗(丂))).is_empty()}const 傧:F=4;const 俑:F=5;#[derive(Clone)]enum 乀{价(L),从(K<L>),}impl
乀{fn 丆(&self)->&[L]{match self{乀::价(世)=>std::slice::from_ref(世),乀::从(丆)=>丆,}}}fn 井(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 借(j:&I,万:&mut Vec<乀>){万.clear();if
j.东().is_some(){return;}let 丂=j.丠();let 乽=j.丱().亩();let mut 乃=[G::T;4];let 伥=j.佝(丂);for 七 in 1..=乽{乃[F::from(七)]=伥[F::from(七)-1];}for 丑 in j.亝().iter(){let
Some((两,七))=j.仟(丑)else{continue;};let 丞=G::q(丑).专()&乃[F::from(七)];for 乛 in 丞.iter(){let(x,y)=井(乛);万.push(乀::价(L::亡{两,x,y}));}}let 三=j.三(丂);let 丁=j.丁(丂);let
丫=j.伱(丂);let 冂=match 傿{0=>丫,1=>{let 伣=j.map().丕.丒(丁).专()&丁;丫.丒(丁)|伣}_=>丫.丒(丁),};for 七 in 1..=乽{let 上=10*C::from(七);if 三<上{break;}let mut 业=冂&乃[F::from(七)];for
儶 in 1..七{业=业.丒(乃[F::from(儶)]);}let 六=偼&&七==1&&j.举()>=伝;for q in 业.iter(){if 六&&億(j,丂,乃[1],q){continue;}let(x,y)=井(q);万.push(乀::价(L::亏{七,x,y}));}}if 三>=亯{let
丽=j.丗(丂)&丫&j.仔();if j.丱().佐(){let mut 丨=丽&j.map().丨;if 丨.count()>=2{丨=倍(丨,&偘(j,1-丂));}for q in 丨.iter(){let(x,y)=井(q);万.push(乀::价(L::亰{x,y}));}}if j.丱().传(){let
伣=j.map().丕.丒(j.丗(丂)).专();let 业=(丽&伣).丒(j.map().丨);let 临=临(j,1-丂);let 似=C::from((临&j.丁(丂)).count());let 乓=佚(j,1-丂,false,U[丂]);let 乎={G::T};for q in 业.iter().filter(|&q|{let
众=G::q(q)|G::q(q).专();!(众&乎).is_empty()||儢(j,q,似,临,乓)}){let(x,y)=井(q);万.push(乀::价(L::亖{x,y}));}}}let 儡=match 僐{1=>亯,2=>10,_=>C::MAX,};if 三>=儡{let 临=临(j,1-丂);let
伲=j.map().丕.丒(j.丗(丂)|j.丗(1-丂));for 丑 in(j.亝()&临).iter(){let Some((两,七))=j.仟(丑)else{continue;};let 丞=G::q(丑).专()&乃[F::from(七)]&伲;let(侣,侤)=井(丑);let 伄={if
j.map().丨.test(丑){continue;}L::亖{x:侣,y:侤}};for 乛 in 丞.iter(){let(x,y)=井(乛);万.push(乀::从(vec![L::亡{两,x,y},伄]));}}}if 三>=亯&&j.丱().传(){儕(j,&乃,万);}for 个 in
倐(j,俑,三,傧){if 个.丆.len()>1{万.push(乀::从(个.丆));}}if let Some(乓)=侙(j,U[1-丂],三){if 乓.丆.len()>1{万.push(乀::从(乓.丆));}}}fn 儕(j:&I,乃:&[G;4],万:&mut Vec<乀>){let 丂=j.丠();let
乆=1-丂;let 临=临(j,乆);let 串=j.丗(丂);let 丟=j.丗(乆);let 伣=丟.专();let 丨=j.map().丨;for 丑 in(j.亝()&临&j.丁(丂)).iter(){if 丨.test(丑){continue;}let Some((两,七))=j.仟(丑)else{continue;};let
僭=j.map().乕(丑,U[乆]);let 丞=G::q(丑).专()&乃[F::from(七)];let(侣,侤)=井(丑);for 乛 in 丞.iter(){let 侓=match 傅{1=>串.test(乛)&&j.map().乕(乛,U[乆])>僭,2=>串.test(乛)&&伣.test(乛),_=>串.test(乛)||(丟.test(乛)&&乛!=U[乆]),};if!侓{continue;}let(x,y)=井(乛);万.push(乀::从(vec![L::亡{两,x,y},L::亖{x:侣,y:侤},]));}}}const
俪:F=1<<10;const 侎:F=40;type 傄=([P;侎],K<仵>);thread_local!{static 俐:RefCell<K<O<傄>>> =RefCell::new(vec![None;俪]);}fn 倐(j:&I,亨:F,丩:C,与:F)->K<仵>{let(亷,hash)=亷(j,亨,丩,与);let
亂=(hash as F)&(俪-1);let 们=俐.with(|c|match&c.borrow()[亂]{Some((k,丮))if*k==亷=>Some(丮.clone()),_=>None,});if let Some(丮)=们{return 丮;}let 丮=儀(j,亨,丩,与);俐.with(|c|c.borrow_mut()[亂]=Some((亷,丮.clone())));丮}fn
亷(j:&I,亨:F,丩:C,与:F)->([P;侎],P){let 丂=j.丠();let 亸=1-丂;let 偝=j.丅(丂).丒(j.丁(丂));let 交=j.丅(亸)|偝;let mut k=[0u64;侎];let mut i=0;let mut 习=|b:G|{k[i..i+3].copy_from_slice(&b.亻());i+=3;};习(j.丗(亸));习(j.丁(亸));习(j.丅(亸));for
七 in 1..=3u8{习(j.仡(七)&交);}习(j.並());习(j.乢());习(j.丗(丂));习(j.丁(丂));习(偝);习(j.map().丕);k[36]=j.三(丂)as P;k[37]=j.丢(丂)as P;k[38]=丩 as P;let 东=match j.东(){None=>0,Some(九::但)=>1,Some(九::争(伿))=>2+伿
as P,};k[39]=丂 as P|(j.丱()as P)<<2|东<<8|(亨 as P)<<16|(与 as P)<<32;let mut h:P=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
伝:Z=8;const 俣:J=2;const 僜:C=6;fn 乷(j:&I,一:F)->G{侰(j,一,俣)}fn 侰(j:&I,一:F,丑:J)->G{let mut 乷=G::T;if 丑>3{return 乷;}for 七 in 丑.max(1)..=3{乷|=j.仡(七);}乷&j.丅(一)&j.丁(一)}fn
临(j:&I,乳:F)->G{let 丩=j.三(乳)+j.丢(乳);兖(j,乳,乷(j,乳),丩)}fn 仫(j:&I,一:F)->G{临(j,1-一)&j.丁(一)}fn 促(j:&I,一:F)->C{C::from(仫(j,一).count())}const 俢:C=3;fn 儻(业:C)->C{业/俢}const
傲:C=60;fn 並(j:&I,一:F,仫:G)->C{let 丁=j.丁(一);let 仧=j.並()&丁;let safe=C::from(仧.丒(仫).count());let 乎=C::from((仧&仫).count());let 业=C::from(丁.count());let 俺=if
j.举()<=傁{业/傀+偿}else{儻(业)};俺*safe+俺*傲*乎/100}fn 偠(j:&I,一:F)->C{{return 0;}}const 傁:Z=15;const 偿:C=4;const 傀:C=俢;const 僋:C=2;const 僌:J=2;fn 偪(j:&I,一:F)->C{let
丁=j.丁(一);let 乆={j.丁(1-一)};let 丈=偔(丁,乆,一,俯);let 们=修.with(|云|{let 亂=&云.borrow()[丈];(亂.0==丁&&亂.1==乆&&亂.2==一 as J+1).then_some(亂.3)});if let Some(丏)=们{return
丏;}let 丏={冎(j,一,丁,乆)};修.with(|云|云.borrow_mut()[丈]=(丁,乆,一 as J+1,丏));丏}fn 偔(丁:G,丙:G,一:F,兩:F)->F{let[a,b,c]=丁.亻();let[e,f,g]=丙.亻();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^一
as P).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;(hash as F)&(兩-1)}fn 冎(j:&I,一:F,丁:G,乆:G)->C{let 久=U[一];if!丁.test(久){return 0;}let 个=侴(丁).丒(G::q(久));if
个.is_empty(){return 0;}let 丕=j.map().丕;let mut 丫=乆&丕;for _ in 0..僌{丫=(丫|丫.专())&丕;}let 乲=个&丫;if 乲.is_empty(){return 0;}let 丈=偔(丁,乲,一,俞);let 们=保.with(|云|{let
亂=&云.borrow()[丈];(亂.0==丁&&亂.1==乲&&亂.2==一 as J+1).then_some(亂.3)});if let Some(丏)=们{return 丏;}let 丏=偫(丁,久,乲);debug_assert_eq!(丏,冏(丁,久,丫));保.with(|云|云.borrow_mut()[丈]=(丁,乲,一
as J+1,丏));丏}const 俯:F=1<<15;const 俞:F=1<<12;thread_local!{static 修:仴<K<(G,G,J,C)>> =仴::new(vec![(G::T,G::T,0,0);俯]);static 保:仴<K<(G,G,J,C)>> =仴::new(vec![(G::T,G::T,0,0);俞]);}fn
侴(丁:G)->G{let n=丁.佴();let s=丁.併();let e=丁.偑();let w=丁.偒();let 兀=e.佴();let 元=w.佴();let 兡=e.併();let 其=w.併();let 儫=[n&兀&e,e&兡&s,s&其&w,w&元&n];let 仌=|a:G,b:G|(a|b).丒(a&b);let
俳=|[a,b,c,d]:[G;4]|{let(偋,俽)=(仌(a,b),a&b);let(偌,俿)=(仌(c,d),c&d);let t=偋&偌;let 俾=仌(俽,俿);(仌(偋,偌),仌(俾,t),(俽&俿)|(t&俾))};let(儣,倣,儤)=俳([n,e,s,w]);let(儊,倔,儋)=俳(儫);let
俷=儊.丒(儣);let 偰=仌(倣,倔);let 儁=仌(偰,俷);let 僮=倔.丒(倣)|俷.丒(偰);let 儂=仌(仌(儤,儋),僮);丁&(儁|儂)}fn 冏(丁:G,久:F,丫:G)->C{if!丁.test(久){return 0;}let 丷=(侴(丁)&丫).丒(G::q(久));let
丏=偫(丁,久,丷);debug_assert_eq!(丏,冐(丁,久,丫));丏}fn 偫(丁:G,久:F,mut 丷:G)->C{if!丁.test(久){return 0;}let 乫=丁.count();let mut 乲=0i64;let mut 仆=0i64;let mut 俲=|丵:G|{let
个=C::from(乫-1-丵.count());if 个>0{乲+=4;仆=仆.max(4*个);}};let mut 丼=G::q(久);while!丷.is_empty(){let 亦=(丼.专()&丁).丒(丼);if 亦.is_empty(){for _ in 丷.iter(){俲(丼);}break;}for
v in(亦&丷).iter(){let 乪=丁.丒(G::q(v));let mut 丵=丼;loop{let 丄=(丵|丵.专())&乪;if 丄==丵{break;}丵=丄;}俲(丵);}丷=丷.丒(亦);丼|=亦;}(乲+仆)/4}fn 冐(丁:G,久:F,丫:G)->C{if!丁.test(久){return
0;}let 乫=丁.count();let mut 乲=0i64;let mut 仆=0i64;for v in(侴(丁)&丫).iter(){if v==久{continue;}let 乪=丁.丒(G::q(v));let mut 丵=G::q(久);loop{let 丄=(丵|丵.专())&乪;if
丄==丵{break;}丵=丄;}let 个=C::from(乫-1-丵.count());if 个>0{乲+=4;仆=仆.max(4*个);}}(乲+仆)/4}fn 入(j:&I,一:F)->C{僋*(偪(j,1-一)-偪(j,一))}fn 們(j:&I,一:F)->C{if j.三(一)+j.丢(一)>=0{return
0;}偧(j,j.丅(一)&j.丁(一))}const 傦:C=15;const 僤:[C;2]=[3,1];const 僢:[C;2]=[4,20];fn 佬(j:&I,一:F)->[C;3]{侬(j,j.丅(一)&j.丁(一))}#[cfg(any(test,feature="analysis"))]fn
冝(j:&I,一:F)->C{侾(佬(j,一))}fn 侾([_,偦,俅]:[C;3])->C{let 俸=|七:F|(3-僤[七])*僢[七];-傦*偦+俸(0)*偦+俸(1)*俅}const 傕:C=0;const 傘:C=3;const 傗:C=100;fn 偙(伌:C)->C{if 伌<0{return
0;}傕+傘*伌.min(傗)/2}const 侉:J=2;const 俜:C=1;const 俛:C=3;const 傚:J=3;fn 仄(j:&I,一:F)->C{let 丕=j.map().丕;let mut 丅=G::T;for 七 in 1..=傚.min(3){丅|=j.仡(七);}let
丅=丅&j.丅(一)&j.丁(一);if 丅.is_empty(){return 0;}let mut 介=丕.丒(j.丗(一));let mut 交=G::T;let mut 丞=0;for 乕 in 1..=俛{介=(介|介.专())&丕;let 亶=(丅&介).丒(交);丞+=(乕-1)*C::from(亶.count());交|=亶;if
交==丅{return 俜*丞;}}丞+=俛*C::from(丅.丒(交).count());俜*丞}const 僗:C=1;const 僔:Z=7;const 僓:C=2;const 僕:M=false;const 僖:C=0;fn 佸(j:&I,一:F)->C{兵(j,一,(僗,僔,僓,僕,僖),)}fn
兵(j:&I,一:F,(丛,丑,亿,伄,值):(C,Z,C,M,C),)->C{if 丛==0||j.举()<丑{return 0;}let 丕=j.map().丕;let mut 丅=j.丅(一)&j.丁(一)&j.仡(1);if 伄{let mut 丫=j.丅(1-一);for _ in 0..2{丫=(丫|丫.专())&丕;}丅=丅.丒(丫);}if
丅==G::T{return 0;}let 偣=j.亁(一,1).丒(j.丗(一));let 兜=j.丗(一)|偣;let mut 介=偣;let mut 交=G::T;let mut 丞=0;let mut 倽=0;for 乕 in 1..亿{介=(介|介.专())&兜;let 亶=(丅&介).丒(交);丞+=(乕-1)*C::from(亶.count());if
乕==1&&值!=0&&一==j.丠(){倽=C::from((亶&j.亝()).count());}交|=亶;if 交==丅{break;}}丞+=(亿-1)*C::from(丅.丒(交).count());丛*丞+值*倽}fn 仂(j:&I,一:F)->C{{return 0;}}fn 倎(j:&I,一:F)->C{{return
0;}}fn 偗(j:&I,一:F,仫:G)->C{{return 0;}}const 傞:C=4;const 傟:C=4;#[cfg(any(test,feature="analysis"))]fn 伐(j:&I,一:F)->C{if j.举()<伝{return 0;}倹(佬(j,一))}fn 倸(j:&I,乼:[C;3])->C{if
j.举()<伝{return 0;}倹(乼)}fn 倹([光,_,_]:[C;3])->C{傟*(光-傞).max(0)}const 僥:C=8;fn 乞(j:&I,一:F)->(G,G){let 丁=j.丁(一);let 亥=丁&j.丗(1-一).专();let 乢=j.乢()&丁;(亥,亥&(乢|乢.专()))}fn
偩(j:&I,一:F)->C{if(j.乢()&j.丁(一)).is_empty(){return 0;}僥*C::from(乞(j,一).1 .count())}const 傋:C=4;const 傊:C=0;const 傌:Z=14;const 傉:C=2;fn 仳(j:&I,一:F)->C{{return
0;}}struct 俚{丕:G,乻:G,乥:G,}thread_local!{static 傍:仴<O<俚>> =const{仴::new(None)};}fn 儝(j:&I)->(G,G){傍.with(|q|{let mut 乣=q.borrow_mut();let 丕=j.map().丕;if
乣.as_ref().is_none_or(|z|z.丕!=丕){let 仱=仱(j);let mut 乻=G::T;for c in 丕.iter(){if 仱[c]<=傉{乻.严(c);}}*乣=Some(俚{丕,乻,乥:佩(j),});}乣.as_ref().map_or((G::T,G::T),|z|(z.乻,z.乥))})}fn
互(j:&I,一:F)->C{if j.举()>傌{return 0;}let(乻,乥)=儝(j);let mut 乫=0;let 丰=|买:G|C::from(买.count());let(主,丟)=(j.丁(一),j.丁(1-一));乫+=傋*(丰(主&乻)-丰(丟&乻));乫+=傊*(丰(主&乥)-丰(丟&乥));乫}fn
儙(j:&I,一:F)->C{{return 0;}}const 傡:C=20;const 傢:O<Z> =Some(45);const 傠:O<Z> =Some(30);fn 倝(j:&I,一:F)->C{let 俅=j.丅(一)&j.丁(一)&j.仡(3);C::from((俅&j.丁(1-一).专()).count())}fn
儭(j:&I,一:F)->C{let 丽=j.map().丕.丒(j.丗(0)|j.丗(1)).count();let 乎=|儛:O<Z>|儛.is_some_and(|僬|丽<=僬);let mut 仮=0;if 乎(傢){仮+=倝(j,一);}if 乎(傠){仮-=倝(j,1-一);}傡*仮}const
佋:F=17;const 僦:O<C> =Some(1000);const 俰:[C;佋]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const 俦:(Z,Z)=(5,15);const 俧:[C;佋]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const
僁:M={let mut i=0;let mut 倓=false;while i<佋{倓|=俧[i]!=俰[i];i+=1;}倓};fn 亓(佻:C,代:C)->C{if 代==100{佻}else{佻*代/100}}fn 儎(j:&I,一:F)->C{let(亷,hash)=儏(j,一);let 亂=(hash
as F)&(俗-1);let 们=俖.with(|云|{let 云=云.borrow();let(k,v)=&云[亂];(*k==亷).then_some(*v)});if let Some(丏)=们{return 丏;}let 不=j.举();let 亄=if 僁&&(俦.0..=俦.1).contains(&不){&俧}else{&俰};let
丏=儐(j,一,亄);俖.with(|云|云.borrow_mut()[亂]=(亷,丏));丏}const 俗:F=1<<12;const 佇:F=45;thread_local!{static 俖:仴<K<([P;佇],C)>> =仴::new(vec![([P::MAX;佇],0);俗]);}fn
儏(j:&I,一:F)->([P;佇],P){let mut k=[0u64;佇];let mut i=0;let mut 习=|b:G|{k[i..i+3].copy_from_slice(&b.亻());i+=3;};for s in 0..2{习(j.丗(s));习(j.丁(s));习(j.丅(s));}for
七 in 1..=3u8{习(j.仡(七));}习(j.並());习(j.乢());习(j.亝());习(j.map().丕);习(j.map().丨);k[39]=j.三(0)as P;k[40]=j.三(1)as P;k[41]=j.丢(0)as P;k[42]=j.丢(1)as P;k[43]=(一
as P)|(j.丠()as P)<<2|(j.丱()as P)<<4|P::from(j.举())<<8;let 东=match j.东(){None=>0,Some(九::但)=>1,Some(九::争(伿))=>2+伿 as P,};k[44]=东;let mut h:P=0;for&i in&傒{h=h.wrapping_add(k[i].wrapping_mul((2*i
as P+1).wrapping_mul(0x9e3779b97f4a7c15)),);}h=(h^(h>>31)).wrapping_mul(0x517cc1b727220a95);(k,h^(h>>29))}const 傒:[F;29]=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,27,28,29,30,31,32,39,40,41,42,43,];#[inline(always)]fn
儐(j:&I,一:F,w:&[C;佋])->C{let 乷=[侰(j,一,侉),侰(j,1-一,侉),];let 倞=俣==侉;let mut 侷=[G::T;2];let 乼=[佬(j,一),佬(j,1-一)];let 仙=[侻(j,一,乼[0]),侻(j,1-一,乼[1]),];let(丘,亜)=if
倞{倘(j,一,&仙,||{let(串,克)=倯(j,一,乷[0]);let(丟,兹)=倯(j,1-一,乷[1]);侷=[克,兹];[串,丟]})}else{儒(j,一,乷)};let 做=偙(亜[0])-偙(亜[1]);if j.东().is_some(){return 丘+做;}let 丘=match
僦{Some(偁)if 僼(j,j.丠())=>{let 丘=if 一==j.丠()&&丘<=-亾/4{丘+亾/2}else{丘};if 一==j.丠(){丘+偁}else{丘-偁}}_=>丘,};let mut 丘=丘+亓(做,w[6]);if w[..6].iter().any(|&x|x!=100){for(i,&代)in
w.iter().enumerate().take(5){let 佯=仙[0][i]-仙[1][i];丘+=亓(佯,代)-佯;}let 偂=佰(亜[0])-佰(亜[1]);丘+=亓(偂,w[5])-偂;}let(串,丟)=if 倞{(侷[1]&j.丁(一),侷[0]&j.丁(1-一),)}else{(仫(j,一),仫(j,1-一))};let
似=C::from(丟.count())-C::from(串.count());丘-佸(j,一)+佸(j,1-一)-仂(j,一)+仂(j,1-一)-倎(j,一)+倎(j,1-一)-倸(j,乼[0])+倸(j,乼[1])-偠(j,一)+偠(j,1-一)+偗(j,一,串)-偗(j,1-一,丟)+亓(-2*們(j,一)+2*們(j,1-一),w[7])+亓(入(j,一),w[8])+亓(侾(乼[0])-侾(乼[1]),w[9],)+亓(-仄(j,一)+仄(j,1-一),w[10])+亓(僜*似/4,w[11])+亓(並(j,一,串)-並(j,1-一,丟),w[12],)+亓(偩(j,一)-偩(j,1
-一),w[13])+亓(互(j,一),w[14])+亓(仳(j,一),w[15])+亓(儙(j,一),w[16])+儭(j,一)}const 傱:Z=16;const 傜:J=0;const 傂:J=0;const 傃:Z=20;const 僎:J=0;fn 候(不:Z)->M{(伝..=傃).contains(&不)}fn
儩(不:Z)->M{(伝..=傱).contains(&不)}fn 兞(j:&I)->G{let 丂=j.丠();(j.丁(丂)&j.仔()&j.map().丨).丒(临(j,1-丂))}fn 僾(j:&I)->O<F>{let 丨=兞(j);if 丨.is_empty(){return None;}let
仨=偘(j,1-j.丠());倍(丨,&仨).iter().next()}fn 兮(j:&I)->(I,K<L>){let mut 丬=j.clone();let mut 並=K::new();{return(丬,並);}}fn 優(j:&I)->(I,K<L>){let mut 丬=j.clone();let
mut 並=K::new();{return(丬,並);}}fn 兢(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 佑(j:&I,丆:&[L])->O<I>{let mut 丄=j.clone();丆.iter().all(|&c|丄.乒(c)).then_some(丄)}fn
冀(j:&I,下:&[L])->K<L>{let 丂=j.丠();let mut 下=下.to_vec();for i in 0..下.len(){if!matches!(下[i],L::亖{..}){continue;}let mut 偮=下.clone();偮.remove(i);let(Some(偭),Some(偯))=(佑(j,&下),佑(j,&偮))else{continue;};if
促(&偯,丂)>促(&偭,丂)||佚(&偯,1-丂,false,U[丂])<佚(&偭,1-丂,false,U[丂]){continue;}let Some(乐)=佑(j,&下[..i]).and_then(|中|僾(&中))else{continue;};let(x,y)=井(乐);let mut 为=下.clone();为[i]=L::亰{x,y};if
佑(j,&为).is_some(){下=为;}}下}struct 僚{冞:僡,丅:K<(Z,F,[J;傝])>,}const 佂:F=1;const 僅:F=0;const 俔:O<F> =None;const 偽:乶=2000.0;#[derive(Clone,Copy,PartialEq)]enum
予{任,佅,俙,}#[derive(Clone,Copy)]struct 佉{五:Z,亊:F,仚:F,仭:予,丽:M,}const 傴:乶=1000.0;const 傈:优=50;const 傥:乶=4000.0;const 傤:O<佉> =Some(佉{五:100,亊:2,仚:2,仭:予::任,丽:true,});const
傶:O<(C,F)> =Some((15,99));const 傯:F=8*佂;const 僄:F=3*佂;const 储:F=32*佂;const 僆:P=300*佂 as P;const 偻:乶=0.75;const 傑:O<Z> =Some(6);const 傏:M=false;const 傎:C=10;const
傐:Z=6;#[derive(Clone,Copy)]struct 乗{乚:O<乜>,丳:O<乜>,乔:O<乜>,二:P,}#[derive(Default)]struct 佌{丆:K<L>,侜:F,亲:P,丝:F,丣:F,倃:F,亳:F,丘:O<C>,乇:M,偞:M,伷:F,}#[derive(Clone)]struct
乺{丆:K<L>,伧:C,}struct 亢{丆:K<L>,両:I,first:O<P>,丌:O<K<乺>>,}type 件=HashMap<P,C,BuildHasherDefault<來>>;struct 仹{丂:F,之:M,与:乗,亲:P,伅:件,仛:O<K<乀>>,佷:M,乖:O<会>,伀:(F,F),仉:K<(F,C)>,}const
僒:C=0;const 僂:C=25;const 偶:M=true;const 偵:M=false;const 側:O<J> =None;fn 仉(j:&I,丂:F)->K<(F,C)>{j.丅(1-丂).iter().filter_map(|q|{j.仟(q).map(|(_,七)|(q,10*C::from(七)))}).collect()}fn
兙(仉:&[(F,C)],両:&I,丂:F)->C{let(串,丟)=(両.丗(丂),両.丁(1-丂));仉.iter().filter(|&&(q,_)|串.test(q)||!丟.test(q)).map(|&(_,上)|上).sum()}fn 僳(j:&I,丝:&[乺],万:&mut Vec<乀>){let
仚=丝.iter().map(|乍|乍.丆.as_slice());僴(j,仚,(偶,偵,側),万,);}fn 僴<'a>(j:&I,仚:impl Iterator<Item=&'a[L]>,(乢,专,七):(M,M,O<J>),万:&mut Vec<乀>,){let 丂=j.丠();let 主=j.丁(丂);let
mut 伫=G::T;for 乍 in 仚{for 世 in 乍{if let L::亏{x,y,..}|L::亡{x,y,..}=*世{let q=F::from(y)*Y+F::from(x);if 主.test(q){伫|=G::q(q);}}}}if 伫.is_empty(){return;}let
丽=j.仔()&主;let 三=j.三(丂);let 偃=|世:L,万:&mut Vec<乀>|{if!万.iter().any(|a|a.丆()==[世]){万.push(乀::价(世));}};if 乢&&三>=亯&&j.丱().传(){let mut 业=伫;if 专{业|=伫.专();}for
q in(业&丽).丒(j.map().丨).iter(){let(x,y)=井(q);偃(L::亖{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.丱().亩()){if 三>=10*C::from(七){for q in(伫&丽).iter(){let(x,y)=井(q);偃(L::亏{七,x,y},万);}}}}fn
侕(j:&mut I,丆:&[L])->M{丆.iter().all(|&世|j.乒(世))}fn 些(丆:&[L])->P{let mut hash:P=0xcbf29ce484222325;for 世 in 丆{let(事,a,b,c)=match*世{L::亡{两,x,y}=>(1,P::from(两),x,y),L::亏{七,x,y}=>(2,P::from(七),x,y),L::亰{x,y}=>(3,0,x,y),L::亖{x,y}=>(4,0,x,y),};let
亠=事|a<<8|P::from(b)<<40|P::from(c)<<48;hash=(hash^亠).wrapping_mul(0x0100000001b3);}hash}fn 侑(両:&I,乍:&[L])->I{俀(&侒(両),乍)}fn 侒(両:&I)->I{let mut 丄=両.clone();丄.作();丄}fn
俀(不:&I,乍:&[L])->I{let mut 丄=不.clone();for&世 in 乍{丄.乒(世);}丄.作();丄}fn 仕(j:&I)->O<K<L>>{let 丂=j.丠();let 且=U[1-丂];let 伖=|为:&I|为.东()==Some(九::争(丂));for q in
j.亝().iter(){if j.map().乕(q,且)!=1{continue;}let Some((两,_))=j.仟(q)else{continue;};let(x,y)=井(且);let 世=L::亡{两,x,y};let mut 为=j.clone();if 为.乒(世)&&伖(&为){return
Some(vec![世]);}}let 乓=侙(j,且,j.三(丂))?;let mut 为=j.clone();(侕(&mut 为,&乓.丆)&&伖(&为)).then_some(乓.丆)}fn 兴(j:&I,一:F,乬:C)->M{let 上=倊(j,一,j.丅(一),U[1-一]);上!=乮&&j.三(一)+乬*j.丢(一)>=上}fn
偟(j:&I)->M{let 丂=j.丠();{return false;}}impl 仹{fn 俻(&self,両:&I)->M{self.佷&&両.东()!=Some(九::争(self.丂))&&!兴(両,self.丂,僒)}fn 亃(&self)->M{self.亲>=self.与.二||self.与.乚.is_some_and(|t|乜::now()>=t)}fn
丘(&mut self,両:&I,丝:&[乺],伤:C)->C{self.亲+=1;self.佱(両,丝,伤)}fn 佱(&self,両:&I,丝:&[乺],伤:C)->C{let l=self;if 両.东()==Some(九::争(l.丂)){return 亾;}let 仁=l.仁(両);if 丝.is_empty(){return
l.丏(両).saturating_add(仁);}let 伤=伤.saturating_sub(仁);let mut 令=C::MAX;let 不=侒(両);for 乍 in 丝{令=令.min(l.丏(&俀(&不,&乍.丆)));if 令<=伤{break;}}令.saturating_add(仁)}fn
仁(&self,両:&I)->C{if self.仉.is_empty(){return 0;}兙(&self.仉,両,self.丂)*僂/100}fn 丏(&self,j:&I)->C{let 佒=儎(j,self.丂);match&self.乖{Some(乖)if j.东().is_none()=>佒+乖.佻(j,self.丂),_=>佒,}}fn
佶(&self,久:&I,义:&I)->O<僚>{{None}}fn 俴(&self,乯:&mut Vec<乀>){if let Some(乖)=&self.乖{for 兏 in&乖.伷{乯.push(乀::从(兏.clone()));}}}#[allow(clippy::too_many_arguments)]fn
兎(&mut self,义:&I,仿:C,乯:&[乀],乌:&[(C,F)],书:&mut[M],丝:&[乺],伂:&mut 件,侪:M,)->(O<(F,I,C)>,M){let mut 丐=None;let mut 体=仿;for&(佫,丈)in 乌{if 书[丈]{continue;}if 侪&&佫!=C::MAX&&佫<=体-仿{return(丐,true);}if
self.亃(){return(丐,false);}书[丈]=true;let 丆=乯[丈].丆();let mut 丄=义.clone();if!侕(&mut 丄,丆)||self.俻(&丄){伂.insert(些(丆),C::MIN/4);continue;}let 丘=self.丘(&丄,丝,体);伂.insert(些(丆),丘-仿);if
丘>体{体=丘;丐=Some((丈,丄,丘));}}(丐,false)}fn 佖(&mut self,久:&I,丝:&[乺],伡:&[P],僺:M)->亢{let l=self;let mut first=None;let mut 义=久.clone();let mut 丆=K::new();let
mut 仿=l.丘(&义,丝,C::MIN);let mut 伂=件::default();let mut 乯=K::new();let mut 乌=K::new();while 义.东().is_none()&&!l.亃(){if 丆.is_empty()&&僺{match&l.仛{Some(仛)=>乯.clone_from(仛),None=>{借(&义,&mut
乯);if let Some(乖)=l.乖.as_ref().filter(|g|g.充){乯.push(乀::从(乖.下.clone()));}l.俴(&mut 乯);l.仛=Some(乯.clone());}}}else{借(&义,&mut 乯);l.俴(&mut 乯);}僳(&义,丝,&mut
乯);let 佶=l.佶(久,&义);乌.clear();for(丈,亣)in 乯.iter().enumerate(){let k=些(亣.丆());let 佫=伂.get(&k).or(l.伅.get(&k)).copied();乌.push((佫.unwrap_or(C::MAX),丈));}let
mut 侶=false;if!侶{乌.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 书=vec![false;乯.len()];if 丆.is_empty(){for(丈,亣)in 乯.iter().enumerate(){书[丈]=伡.contains(&些(亣.丆()));}}let
mut 丐=None;for 侪 in[true,false]{let(丮,全)=l.兎(&义,仿,&乯,&乌,&mut 书,丝,&mut 伂,侪,);丐=丮;if 丐.is_some()||!全{break;}}let Some((丈,丄,丘))=丐 else{break;};if 丆.is_empty(){first=Some(些(乯[丈].丆()));}丆.extend_from_slice(乯[丈].丆());义=丄;仿=丘;}for(k,亵)in
伂{let 倥=l.伅.entry(k).or_insert(亵);*倥=(*倥).max(亵);}亢{丆,両:义,first,丌:None,}}fn 仚(&self,丄:&I)->K<K<L>>{let mut 万=K::new();if 丄.东().is_some(){return 万;}let
之=丄.丠();let 三=丄.三(之);if let Some(乓)=侙(丄,U[self.丂],三){万.push(乓.丆);}for 个 in 倐(丄,俑+僅,三,僄){万.push(个.丆);}let mut 倠=K::new();償(丄,&mut 倠);万.push(倠);let mut 丟=仹{丂:之,之:true,与:乗{二:僆,..self.与},亲:0,伅:件::default(),仛:None,佷:false,乖:None,伀:(0,0),仉:K::new(),};万.push(丟.佖(丄,&[],&[],true).丆);万.retain(|丆|!丆.is_empty()
);万}fn 俵(&self,両:&I)->K<乺>{let 不=侒(両);self.仚(&不).into_iter().map(|丆|{let 伧=self.丏(&俀(&不,&丆));乺{丆,伧}}).collect()}fn 亳(&mut self,久:&I,亣:&乀,丝:&[乺])->O<亢>{let
mut 丬=久.clone();if!侕(&mut 丬,亣.丆())||self.俻(&丬){return None;}self.亲+=1;let 乪=self.佖(&丬,丝,&[],false);let mut 丆=亣.丆().to_vec();丆.extend_from_slice(&乪.丆);Some(亢{丆,両:乪.両,first:Some(些(亣.丆())),丌:None,})}fn
伬(&self,下:&亢,丝:&[乺])->C{let 丘=self.佱(&下.両,丝,C::MIN);match&下.丌{Some(丌)if!丌.is_empty()=>丘.min(self.佱(&下.両,丌,C::MIN)),_=>丘,}}}impl 仹{fn 儆(&mut self,丣:&[亢],乏:&[O<C>],丝:&[乺],(乴,亅):(O<F>,F),与:乗,乇:&mut
亀,)->O<F>{let 乴=乴?;let 兠=|丈:F|乏[丈].unwrap_or(C::MIN);let mut 乌:K<F> =(0..丣.len()).collect();乌.sort_by_key(|&丈|伙(兠(丈)));let mut 亊:K<F> =乌.into_iter().take(亅).collect();if!亊.contains(&乴){亊.push(乴);}let
mut 产:K<K<I>> =K::new();for&丈 in&亊{let 下=&丣[丈];let mut 偛=K::new();if 下.両.东().is_none(){let mut 丼:K<&[L]> =K::new();let 丌=下.丌.iter().flatten();for 乍 in
丝.iter().chain(丌){if!丼.contains(&乍.丆.as_slice()){丼.push(&乍.丆);偛.push(侑(&下.両,&乍.丆));}}}产.push(偛);}let 乫:F=产.iter().map(K::len).sum();self.伀=(亊.len(),乫);let
mut 丷=乫;let mut 丐:O<(C,M,F)> =None;for(乩,&丈)in 亊.iter().enumerate(){let mut 乔=if 产[乩].is_empty(){self.伬(&丣[丈],丝)}else{C::MAX};for 仭 in&产[乩]{let 丏=self.儯(仭,与,丷,乇);丷-=1;乔=乔.min(丏);}let
些=(乔,丈==乴,伙(乩));let 侗=丐.is_none_or(|(d,t,r)|些>(d,t,伙(r)));if 侗{丐=Some((乔,丈==乴,乩));}}丐.map(|(_,_,乩)|亊[乩])}fn 儯(&self,j:&I,与:乗,丷:F,乇:&mut 亀,)->C{if j.东().is_some(){return
self.丏(j);}let 五=丷.max(1);let 伊=match 与.乔{Some(乔)=>{let 乨=乜::now();let 仲=乔.saturating_duration_since(乨).div_f64(五 as 乶);乗{乚:Some(乨+仲.mul_f64(0.6)),丳:Some(乨+仲),乔:None,二:P::MAX,}}None=>乗{乚:None,丳:None,乔:None,二:(与.二/五
as P).max(1),},};let 丧=係(j,伊,乇,None,(None,None));丧.丘.unwrap_or_else(||self.丏(j))}}fn 允(乏:&[O<C>],侹:&[M],(乸,丈):(C,F),丫:C,mut 佨:impl FnMut(F)->C,)->O<F>{let
mut 仾=(佨(丈),丈);for(丙,丘)in 乏.iter().enumerate(){let 佗=丘.is_some_and(|丘|丘>=乸.saturating_sub(丫));if 丙==丈||!佗||!侹[丙]{continue;}let 丏=佨(丙);if 丏>仾.0{仾=(丏,丙);}}(仾.1!=丈).then_some(仾.1)}fn
儱(与:乗,五:Z)->乗{let 乨=乜::now();let 佯=乶::from(五)/100.0;let 个=|t:乜|乨+t.saturating_duration_since(乨).mul_f64(佯);乗{乚:与.乚.map(个),丳:与.丳.map(个),乔:None,二:(优::from(与.二)*优::from(五)/100).max(1)as
P,}}impl 仹{fn 兂(&self,丣:&[亢],乏:&[O<C>],丝:&[乺],(乸,丈):(C,F),(丫,令):(C,F),)->O<F>{let l=self;let 佨=|下:&亢|{if 下.両.东()==Some(九::争(l.丂)){return 亾;}let 仁=l.仁(&下.両);let
丌=下.丌.as_deref().unwrap_or(&[]);let mut 仢:K<C> =丝.iter().chain(丌).map(|乍|l.丏(&侑(&下.両,&乍.丆))).collect();if 仢.is_empty(){return l.丏(&下.両).saturating_add(仁);}仢.sort_unstable();仢.truncate(令.max(1));let
伓:C=仢.iter().fold(0i64,|a,&v|a.saturating_add(v));(伓/仢.len()as C).saturating_add(仁)};let 侹:K<M> =丣.iter().map(|下|下.丌.is_some()).collect();允(乏,&侹,(乸,丈),丫,|i|佨(&丣[i]))}fn
儲(&self,丣:&[亢],乏:&[O<C>],丝:&[乺],(乴,乧):(O<F>,佉),(亴,乇):(乗,&mut 亀),)->O<F>{let 乴=乴?;let 伌=Duration::from_secs_f64(傥/1e6*佽().min(100.0),);let 亴=乗{丳:亴.丳.map(|丳|丳.checked_sub(伌).unwrap_or(丳)),..亴};let
事=if 乧.仭==予::佅{予::佅}else{予::任};let mut 乌:K<F> =(0..丣.len()).filter(|&丈|丈!=乴&&乏[丈].is_some()).collect();乌.sort_by_key(|&丈|伙(乏[丈]));let 亊:K<F> =std::iter::once(乴).chain(乌).take(乧.亊.max(1)).collect();let
mut 产:K<K<I>> =K::new();for&丈 in&亊{let 下=&丣[丈];let mut 人:K<(C,I)> =K::new();if 下.両.东().is_none(){let mut 丼:K<&[L]> =K::new();let 丌=下.丌.iter().flatten();for
乍 in 丝.iter().chain(丌){if!丼.contains(&乍.丆.as_slice()){丼.push(&乍.丆);let 丬=侑(&下.両,&乍.丆);人.push((self.丏(&丬),丬));}}}人.sort_by_key(|(伧,_)|*伧);人.truncate(乧.仚.max(1));产.push(人.into_iter().map(|(_,丬)|丬).collect());}let
乫:F=产.iter().map(K::len).sum();let 内=if 乧.丽{优::from(亴.二)*傈/100}else{优::from(亴.二)*优::from(100-乧.五.min(100))/100};let 儺=Duration::from_secs_f64(傴/1e6*佽().min(100.0),);let
儌=(内/乫.max(1)as 优).max(1)as P;let mut 丷=乫;let mut 丐:O<(C,M,F)> =None;for(乩,&丈)in 亊.iter().enumerate(){let mut 乔=if 产[乩].is_empty(){self.伬(&丣[丈],丝)}else{C::MAX};let
倛=|丷:F|match 亴.丳{Some(丳)if 乧.丽=>{丳.saturating_duration_since(乜::now()).div_f64(丷.max(1)as 乶)>=儺}_=>true,};let mut 事=事;let mut 倄=true;if 乧.丽&&事==予::任&&!产[乩].is_empty()&&!倛(丷){if
乧.仭==予::俙{事=予::佅;}else if 乩==0{return None;}else{丷-=产[乩].len();continue;}}for 仭 in&产[乩]{if 亴.丳.is_some_and(|丳|乜::now()>=丳){return 丐.map(|(_,_,乩)|亊[乩]);}if
事==予::任&&!倛(丷){倄=false;丷-=1;continue;}let mut 伊=乗{乚:None,丳:None,乔:None,二:儌,};if let Some(丳)=亴.丳{let 乨=乜::now();let 仲=丳.saturating_duration_since(乨).div_f64(丷.max(1)as
乶);let 乚=if 事==予::任{0.6}else{0.9};伊.乚=Some(乨+仲.mul_f64(乚));伊.丳=Some(乨+仲);伊.二=P::MAX;}let 丏=self.儰(仭,事,伊,乇);丷-=1;乔=乔.min(丏);}if!倄{if 乩==0{return None;}continue;}let
些=(乔,丈==乴,伙(乩));let 侗=丐.is_none_or(|(d,t,r)|些>(d,t,伙(r)));if 侗{丐=Some((乔,丈==乴,乩));}}丐.map(|(_,_,乩)|亊[乩])}fn 儰(&self,j:&I,事:予,与:乗,乇:&mut 亀)->C{if j.东().is_some(){return
self.丏(j);}match 事{予::任=>{let 丧=係(j,与,乇,None,(None,None));丧.丘.unwrap_or_else(||self.丏(j))}予::佅|予::俙=>{if 仕(j).is_some(){return 亾;}let mut 丹=仹{丂:self.丂,之:false,与,亲:0,伅:件::default(),仛:None,佷:偟(j),乖:None,伀:(0,0),仉:K::new(),};let
下=丹.佖(j,&[],&[],true);丹.佱(&下.両,&[],C::MIN)}}}}fn 倫(丣:&[亢],両:&I)->O<K<乺>>{丣.iter().find(|p|p.丌.is_some()&&p.両.兟(両)).and_then(|p|p.丌.clone())}fn 兘(丮:&[乺],丝:&mut
Vec<乺>)->M{let 乂:K<_> =丝.iter().map(|r|r.丆.clone()).collect();for 乍 in 丮{if 丝.iter().any(|r|r.丆==乍.丆){continue;}丝.push(乍.clone());}丝.sort_by_key(|乍|乍.伧);丝.truncate(傯);丝.iter().map(|r|&r.丆).ne(&乂)}fn
俁(j:&I,与:乗,乇:&mut 亀)->佌{偤(j,与,乇,None)}fn 偤(j:&I,与:乗,乇:&mut 亀,乖:O<会>,)->佌{let 偬=儩(j.举());let 亃=(傂!=0&&候(j.举())&&仕(j).is_none()).then(||兮(j)).filter(|(_,並)|!並.is_empty());let
乑=亃.as_ref().map_or(j,|(丬,_)|丬);let 偏=(僎!=0&&候(j.举())&&仕(乑).is_none()).then(||兢(乑)).filter(|(_,丅)|!丅.is_empty());let 乑=偏.as_ref().map_or(乑,|(丬,_)|丬);let
倩=(偬&&傜!=0&&仕(乑).is_none()).then(||優(乑)).filter(|(_,並)|!並.is_empty());let 佒=倩.as_ref().map_or(乑,|(丬,_)|丬);let mut 丧=係(佒,与,乇,乖,(俔,傤));if let Some((_,並))=倩{丧.丆.splice(0..0,並);}if
let Some((_,丅))=偏{丧.丆.splice(0..0,丅);}if let Some((_,並))=亃{丧.丆.splice(0..0,並);}if 偬&&false{丧.丆=冀(j,&丧.丆);}丧}fn 係(j:&I,与:乗,乇:&mut 亀,乖:O<会>,(乔,乧):(O<F>,O<佉>),)->佌{let
丂=j.丠();let mut 丧=佌::default();if j.东().is_some(){return 丧;}if let Some(丆)=仕(j){丧.丆=丆;丧.丘=Some(亾);return 丧;}let 中=|五:乶|match(与.乚,与.丳){(Some(乚),Some(丳))=>Some(乚+(丳-乚).mul_f64(五)),_=>None,};if
傑.is_some_and(|不|j.举()>=不){乇.両();}if 乇.兒(j){let 丆=乇.不(j,中(0.4));let 僷=丆.iter().any(|世|{matches!(世,L::亏{..}|L::亰{..}|L::亖{..})});let 仄=傏&&!僷&&j.举()>=傐&&j.三(丂)>=傎;if!仄{丧.乇=true;丧.丆=丆;return
丧;}乇.両();}let 亴=与;let 与=乧.filter(|乧|!乧.丽).map_or(与,|乧|儱(与,乧.五));let 中=|五:乶|match(与.乚,与.丳){(Some(乚),Some(丳))=>Some(乚+(丳-乚).mul_f64(五)),_=>None,};let mut
丹=仹{丂,之:false,与:乗{乚:中(偻),..与},亲:0,伅:件::default(),仛:None,佷:偟(j),乖,伀:(0,0),仉:{仉(j,丂)},};let mut 丝=K::new();let mut 丣:K<亢> =K::new();let mut 伡=K::new();let
mut 佞=false;let mut 亳:K<乀> =K::new();let mut 乑=丹.乖.as_ref().filter(|g|g.乑).map(|g|乀::从(g.下.clone()));while 丧.侜<储&&(丣.is_empty()||!丹.亃()){let 侽=match 乑.take(){Some(亣)=>丹.亳(j,&亣,&丝),None=>None,};let
下=if let Some(下)=侽{下}else if 佞{let Some(亣)=亳.pop()else{break;};match 丹.亳(j,&亣,&丝){Some(下)=>下,None=>continue,}}else{丹.佖(j,&丝,&伡,true)};丧.侜+=1;let 偍=丣.iter().any(|p|p.丆==下.丆);let
first=下.first;let 停=丹.亃();let mut 下=下;let mut 倴=false;if!停&&!偍{let 丮=倫(&丣,&下.両).unwrap_or_else(||丹.俵(&下.両));倴=兘(&丮,&mut 丝);下.丌=Some(丮);}if!偍{丣.push(下);}if
停{break;}if!倴&&!佞{match first{Some(first)=>伡.push(first),None=>{佞=true;亳=丹.仛.clone().unwrap_or_default();亳.retain(|a|!伡.contains(&些(a.丆())));let 佶=丹.佶(j,j);let
亵=|a:&乀|{丹.伅.get(&些(a.丆())).copied().unwrap_or(C::MIN)};let mut 侶=false;if!侶{亳.sort_by_key(亵);}}}}}let 儍=!丹.亃();丧.亳=F::from(佞);丧.亲=丹.亲;丧.丝=丝.len();丧.丣=丣.len();let
侩=||与.丳.is_some_and(|t|乜::now()>=t);let mut 乏:K<O<C>> =vec![None;丣.len()];for 丈 in(0..丣.len()).rev(){if 丈+1<丣.len()&&侩(){break;}乏[丈]=Some(丹.伬(&丣[丈],&丝));}let
仯=|乏:&[O<C>]|{let mut 丐:O<(C,F)> =None;for(丈,丘)in 乏.iter().enumerate().rev(){if let Some(丘)=*丘{if 丐.is_none_or(|(乸,_)|丘>乸){丐=Some((丘,丈));}}}丐};let mut
丐=仯(&乏);丹.与.乚=与.丳;while let Some((_,丈))=丐{if 丣[丈].丌.is_some()||侩(){break;}let 丮=倫(&丣,&丣[丈].両).unwrap_or_else(||丹.俵(&丣[丈].両));丣[丈].丌=Some(丮);丧.倃+=1;乏[丈]=Some(丹.伬(&丣[丈],&丝));丐=仯(&乏);}if
let(Some((丫,令)),Some((乸,丈)))=(傶,丐){if!侩(){if let Some(丙)=丹.兂(&丣,&乏,&丝,(乸,丈),(丫,令)){丐=Some((乏[丙].unwrap_or(C::MIN),丙));}}}if let Some(乧)=乧.filter(|乧|!乧.丽||儍){let
乴=丐.map(|(_,丈)|丈);let 仾=丹.儲(&丣,&乏,&丝,(乴,乧),(亴,乇));if let Some(丈)=仾{丐=Some((乏[丈].unwrap_or(C::MIN),丈));}}else if let Some(亅)=乔{let 侽=乜::now();for(丈,丘)in
乏.iter_mut().enumerate(){丘.get_or_insert_with(||丹.伬(&丣[丈],&丝));}丐=仯(&乏);let 乴=丐.map(|(_,丈)|丈);let 侞=丹.儆(&丣,&乏,&丝,(乴,亅),与,乇);if let Some(丈)=侞{丐=Some((乏[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.举(),丹.伀.0,丹.伀.1,J::from(侞.is_some()&&侞!=乴),侽.elapsed
().as_secs_f64()*1000.0);}丧.丘=丐.map(|(丘,_)|丘);if let Some((_,丈))=丐{丧.偞=丹.乖.as_ref().is_some_and(|g|!g.下.is_empty()&&丣[丈].丆.starts_with(&g.下));丧.伷=丹.乖.as_ref().map_or(0,|g|{g.伷.iter().filter(|p|p.iter().all(|c|丣[丈].丆.contains(c))).count()});let
mut 乙=j.clone();for&世 in&丣[丈].丆{if 乙.乒(世){丧.丆.push(世);}}}丧}fn 兑(与:&dyn Fn(乜,Z)->乗,mut 乇:亀,侨:impl BufRead,佮:impl Write,)->Result<(),乤>{let mut 兝=俤::default();乬(侨,佮,|伇,亟,不,乑|match
I::read(伇,亟,亗::侂,不){Ok(j)=>{let 亦=乖(&j,&mut 兝);let 丧=match 亦{Some(乖)=>{偤(&j,与(乑,不),&mut 乇,Some(乖))}None=>俁(&j,与(乑,不),&mut 乇),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",不,丧.侜,丧.亲,丧.丝,丧.倃,丧.亳,J::from(丧.偞),丧.伷,乑.elapsed());僩(&丧.丆)}Err(仪)=>{eprintln!("plan: cannot read the input: {}"
,仪);"WAIT".to_string()}},)}#[derive(Default)]struct 俤{农:BTreeMap<Z,F>,}struct 会{下:K<L>,充:M,乑:M,伷:K<K<L>>,兄:K<(F,C,C)>,偄:C,}impl 会{fn 佻(&self,j:&I,一:F)->C{if
self.偄==0{return 0;}let(主,丟)=(j.丁(一),j.丁(1-一));let mut 乫=0;for&(q,丏,伲)in&self.兄{乫+=if 主.test(q){丏}else if 丟.test(q){-丏}else{伲};}self.偄*乫/4}}fn 乖(j:&I,丝:&mut
俤)->O<会>{let 乨=j.举();{return None;}}const 傝:F=8;enum 偹{写,}struct 僡{一:F,d:[J;Q],乲:G,伄:G,乻:偹,军:M,三:C,}const 偷:乶=45.0;const 傇:乶=800.0;const 俬:乶=1.0;const
働:乶=0.7;fn 与(乑:乜,不:Z)->乗{if let Some(二)=冗("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乗{乚:None,丳:None,乔:None,二,};}let
俁=if 不==1{俬.min(10.0)}else{俬};let 伒=(佽()*俁).min(100.0);let 儿=if 不==1{傇}else{偷};let 丩=Duration::from_secs_f64(儿/1000.0*伒);let 乔=俔.map(|_|{let 伒=佽().min(100.0);乑+Duration::from_secs_f64(偽/1000.0*伒)});乗{乚:Some(乑+丩.mul_f64(働)),丳:Some(乑+丩),乔,二:P::MAX,}}const
傽:F=8;const 傷:仏=仏{业:2,丢:0,三:1,个:1,乲:2,伾:2,临:4,仳:1,乥:0,侖:false,乌:傾,};const 僃:Z=0;const 傾:于=于::侅{亿:6};const 傼:J=J::MAX;const 傹:C=1;const 僝:仦=仦::俏;const 傺:C=16;const
傸:C=0;const 傻:F=32;fn 乇()->亀{兊(傻)}fn 兊(亅:F)->亀{let 亭=仐::仺{乬:傽,亅,丿:傷,佲:僃,};let 丶=僊.iter().map(|&也|丯{佳:傼,仂:傹,佡:傺,住:傸,..也}).collect();亀::丸(亭,丶,丯::位).冕(僝)}fn
main(){let 兰=io::stdin();let 共=io::stdout();if let Err(仪)=兑(&与,乇(),兰.lock(),共.lock()){eprintln!("plan: {}",仪);std::process::exit(1);}}const 僞:&str="CG_TIME_SCALE";fn
佽()->乶{免(冗(僞).ok().as_deref())}fn 免(丏:O<&str>)->乶{丏.and_then(|亟|亟.trim().parse::<乶>().ok()).filter(|伒|伒.is_finite()&&*伒>0.0).unwrap_or(1.0)}const _:()=assert!(傆==16);const
傆:F=16;const 偺:乶=0.4;const 傰:J=4;#[derive(Clone,Copy)]struct 伟{乥:G,倂:G,伯:G,}impl 伟{fn 伵(j:&I)->伟{let(a,伦)=倾(j,U[0]);let(b,佛)=倾(j,U[1]);let 乫=a[U[1]];let
儳=伦[U[1]];let mut 乣=伟{乥:G::T,倂:G::T,伯:G::T,};for q in j.map().丕.iter(){if 伦[q]==J::MAX||佛[q]==J::MAX{continue;}if 伦[q].abs_diff(佛[q])<=1{乣.倂.严(q);}if 伦[q].abs_diff(佛[q])<=傰{乣.伯.严(q);}let
兆=佁::from(伦[q])+佁::from(佛[q])==佁::from(儳);if 乫>0.0&&兆&&q!=U[0]&&q!=U[1]&&a[q]*b[q]/乫>=偺{乣.乥.严(q);}}乣}fn 佩(&self)->G{self.乥&self.伯}}fn 关(j:&I,公:G)->[J;Q]{let
丕=j.map().丕;let mut 万=[J::MAX;Q];let mut 亞=公&丕;let mut 亦=亞;let mut 丛=0u8;while!亦.is_empty(){for q in 亦.iter(){万[q]=丛;}let 丄=(亦.专()&丕).丒(亞);亞|=丄;亦=丄;丛=丛.saturating_add(1);}万}fn
倾(j:&I,丑:F)->([乶;Q],[J;Q]){let 乘=关(j,G::q(丑));let mut 乌:K<F> =j.map().丕.iter().filter(|&c|乘[c]!=J::MAX).collect();乌.sort_by_key(|&c|乘[c]);let mut 丰=[0.0;Q];丰[丑]=1.0;for
q in 乌{if q==丑{continue;}let 乁=G::q(q).专()&j.map().丕;丰[q]=乁.iter().filter(|&n|乘[n]!=J::MAX&&乘[n]+1==乘[q]).map(|n|丰[n]).sum();}(丰,乘)}const Y:F=12;const
Q:F=Y*Y;const 亇:F=4*Y;const 亱:P=(1<<亇)-1;const 佃:P=1|1<<12|1<<24|1<<36;const 侃:P=佃<<11;const 俩:P=(1<<Y)-1;static 偲:[[P;3];Q]=僫();const fn 僫()->[[P;3];Q]{let
mut 偡=[[0u64;3];Q];let mut q=0;while q<Q{let(x,y)=(q%Y,q/Y);let mut 丄=[F::MAX;4];if y>0{丄[0]=q-Y;}if y+1<Y{丄[1]=q+Y;}if x>0{丄[2]=q-1;}if x+1<Y{丄[3]=q+1;}let
mut i=0;while i<4{if 丄[i]!=F::MAX{偡[q][丄[i]/亇]|=1<<(丄[i]%亇);}i+=1;}q+=1;}偡}#[derive(Clone,Copy,Debug,PartialEq)]struct G([P;3]);impl G{const T:G=G([0;3]);const
偱:G=G([亱;3]);#[inline]fn q(q:F)->G{let mut 买=G::T;买.严(q);买}#[inline]fn 乁(q:F)->G{G(偲[q])}#[inline]fn test(self,q:F)->M{(self.0[q/亇]>>(q%亇))&1!=0}#[inline]fn
严(&mut self,q:F){self.0[q/亇]|=1<<(q%亇);}#[inline]fn clear(&mut self,q:F){self.0[q/亇]&=!(1<<(q%亇));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
亻(self)->[P;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 丒(self,丙:G)->G{G([self.0[0]&!丙.0[0],self.0[1]&!丙.0[1],self.0[2]&!丙.0[2],])}#[inline]fn
iter(self)->侁{侁{侭:self.0,中:0,}}#[inline]fn 併(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俩)<<(亇-Y)),(b>>Y)|((c&俩)<<(亇-Y)),c>>Y,])}#[inline]fn 佴(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亱,((b<<Y)&亱)|(a>>(亇-Y)),((c<<Y)&亱)|(b>>(亇-Y)),])}#[inline]fn
偑(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侃&亱,(b>>1)&!侃&亱,(c>>1)&!侃&亱,])}#[inline]fn 偒(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佃&亱,(b<<1)&!佃&亱,(c<<1)&!佃&亱,])}#[inline]fn
专(self)->G{let l=self;l.併()|l.佴()|l.偑()|l.偒()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丙:G)->G{G([self.0[0]&丙.0[0],self.0[1]&丙.0[1],self.0[2]&丙.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丙:G)->G{G([self.0[0]|丙.0[0],self.0[1]|丙.0[1],self.0[2]|丙.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丙:G){*self=*self|丙;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::偱.丒(self)}}struct 侁{侭:[P;3],中:F,}impl Iterator for 侁{type Item=F;#[inline]fn
next(&mut self)->O<F>{let l=self;while l.中<3{let 佧=l.侭[l.中];if 佧!=0{l.侭[l.中]=佧&(佧-1);return Some(l.中*亇+佧.trailing_zeros()as F);}l.中+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{亡{两:Z,x:J,y:J},亏{七:J,x:J,y:J},亰{x:J,y:J},亖{x:J,y:J},}impl L{fn 兾(&self)->乤{match*self{L::亡{两,x,y}=>format!("MOVE {} {x} {y}",两),L::亏{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亰{x,y}=>format!("BUILD MINE {x} {y}"),L::亖{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
僩(丆:&[L])->乤{if 丆.is_empty(){return "WAIT".to_string();}let mut 乄=乤::with_capacity(16*丆.len());for(丈,世)in 丆.iter().enumerate(){if 丈>0{乄.push(';');}乄.push_str(&世.兾());}乄}#[derive(Clone,Copy,PartialEq,Default)]enum
亗{低,冚,僧,#[default]侂,}impl 亗{fn 亩(self)->J{match self{亗::低=>1,_=>3,}}fn 佐(self)->M{matches!(self,亗::僧|亗::侂)}fn 传(self)->M{self==亗::侂}}const 亘:J=J::MAX;struct
亽{乵:G,丕:G,丨:G,乕:Box<[J]>,专:[[[J;4];Q];2],}thread_local!{static 傣:RefCell<O<Arc<亽>>> =const{RefCell::new(None)};}impl 亽{fn 內(乵:G,丨:G)->Arc<亽>{傣.with(|仅|{let
mut 仅=仅.borrow_mut();if let Some(伋)=仅.as_ref(){if 伋.乵==乵&&伋.丨==丨{return Arc::clone(伋);}}let 伋=Arc::new(亽::佔(乵,丨));*仅=Some(Arc::clone(&伋));伋})}fn 佔(乵:G,丨:G)->亽{let
丕=!乵;const 像:[[(亼,亼);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 专=[[[亘;4];Q];2];for(一,丞)in 像.iter().enumerate(){for q in
丕.iter(){let(x,y)=((q%Y)as 亼,(q/Y)as 亼);let mut 丰=0;for&(侟,侠)in 丞{let(伳,伴)=(x+侟,y+侠);if(0..Y as 亼).contains(&伳)&&(0..Y as 亼).contains(&伴){let 丄=伴 as F*Y+伳
as F;if 丕.test(丄){专[一][q][丰]=丄 as J;丰+=1;}}}}}let mut 乕=vec![亘;Q*Q].into_boxed_slice();let mut 侵=[0u8;Q];for 丑 in 丕.iter(){let 仜=&mut 乕[丑*Q..(丑+1)*Q];仜[丑]=0;侵[0]=丑
as J;let(mut 侥,mut 便)=(0,1);while 侥<便{let q=侵[侥]as F;侥+=1;for&丄 in&专[0][q]{if 丄!=亘&&仜[丄 as F]==亘{仜[丄 as F]=仜[q]+1;侵[便]=丄;便+=1;}}}}亽{乵,丕,丨,乕,专,}}#[inline]fn
乕(&self,丑:F,乛:F)->J{self.乕[丑*Q+乛]}}const 傮:Z=100;const 亯:C=15;const 僣:[C;3]=[1,4,20];const U:[F;2]=[0,Q-1];#[derive(Clone,Copy,PartialEq)]enum 九{争(F),但,}enum
了{侌,例(F),佊(F),}#[derive(Clone)]struct I{map:Arc<亽>,丱:亗,丌:[G;2],丁:[G;2],主:G,乡:G,丅:[G;2],七:[G;3],亪:G,仠:[Z;Q],三:[C;2],丢:[C;2],丠:F,举:Z,付:Z,东:O<九>,仗:M,伮:[M;2],}impl
I{fn 兟(&self,丙:&I)->M{let l=self;Arc::ptr_eq(&l.map,&丙.map)&&l.丱==丙.丱&&l.丌==丙.丌&&l.丁==丙.丁&&l.主==丙.主&&l.乡==丙.乡&&l.丅==丙.丅&&l.七==丙.七&&l.亪==丙.亪&&l.仠==丙.仠&&l.三==丙.三&&l.丢==丙.丢&&l.丠==丙.丠&&l.举==丙.举&&l.付==丙.付&&l.东==丙.东}}fn
儠(mut 丵:G,丌:G)->G{loop{let 丄=(丵|丵.专())&丌;if 丄==丵{return 丵;}丵=丄;}}fn 儬(儮:G,q:F)->M{const 僈:[(亼,亼);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
今=Y as 亼;let(x,y)=((q%Y)as 亼,(q/Y)as 亼);let mut 伭=[false;8];for(侲,&(侟,侠))in 伭.iter_mut().zip(僈.iter()){let(伳,伴)=(x+侟,y+侠);*侲=(0..今).contains(&伳)&&(0..今).contains(&伴)&&儮.test((伴*今+伳)as
F);}let Some(乑)=伭.iter().position(|&侲|!侲)else{return true;};let mut 偊=0;let mut 乳=false;let mut 佣=false;for 丛 in 1..=8{let 中=(乑+丛)%8;if 伭[中]{if!佣{佣=true;乳=false;}乳|=中%2==0;}else
if 佣{佣=false;偊+=F::from(乳);}}偊<=1}fn 倡(丵:G,丌:G,q:F)->G{let 乁=G::乁(q);if!(乁&丵).is_empty()&&(乁&丌).丒(丵).is_empty(){丵|G::q(q)}else{儠(丵,丌)}}fn 亚(丌:G,伆:F)->G{if!丌.test(伆){return
G::T;}let mut 丵=G::q(伆);loop{let 丄=(丵|丵.专())&丌;if 丄==丵{return 丵;}丵=丄;}}impl I{fn 丠(&self)->F{self.丠}fn 举(&self)->Z{self.举}fn 东(&self)->O<九>{self.东}fn 丱(&self)->亗{self.丱}fn
伍(&self,一:F)->C{let l=self;let 丅=l.丅[一];l.三[一]+10*C::from((丅&l.七[0]).count())+20*C::from((丅&l.七[1]).count())+30*C::from((丅&l.七[2]).count())}fn 三(&self,一:F)->C{self.三[一]}fn
丢(&self,一:F)->C{self.丢[一]}fn 俉(&self,一:F)->F{self.丅[一].count()as F}fn map(&self)->&亽{&self.map}fn 丗(&self,一:F)->G{self.丌[一]}fn 丁(&self,一:F)->G{self.丁[一]}fn
丅(&self,一:F)->G{self.丅[一]}fn 仟(&self,q:F)->O<(Z,J)>{let l=self;(l.丅[0]|l.丅[1]).test(q).then(||(l.仠[q],l.侫(q)))}fn 亝(&self)->G{self.丅[self.丠]&self.亪}fn
並(&self)->G{self.主}fn 乢(&self)->G{self.乡}fn 冇(&self,q:F)->O<J>{(q<Q&&(self.丅[0]|self.丅[1]).test(q)).then(||self.侫(q))}fn 仡(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
兯(&mut self,一:F){let l=self;let 册=l.仗;if l.仗{debug_assert_eq!(l.丁,[亚(l.丌[0],U[0]),亚(l.丌[1],U[1])]);}else{l.丁=[亚(l.丌[0],U[0]),亚(l.丌[1],U[1])];l.仗=true;}let
儃=l.丅[一].丒(l.丁[一]);l.侸(儃);if!(册&&l.伮==[true;2]){l.倆();}debug_assert_eq!(l.丢,[l.佤(0),l.佤(1)]);l.三[一]+=l.丢[一];if l.三[一]<0{l.三[一]=0;l.侸(l.丅[一]);l.伮[一]=false;}l.亪|=l.丅[一];}fn
倆(&mut self){for 一 in 0..2{self.倅(一);}}fn 倅(&mut self,一:F){self.丢[一]=self.佤(一);self.伮[一]=true;}fn 佤(&self,一:F)->C{let l=self;let 丁=l.丁[一];let 丅=丁&l.丅[一];let
mut 丢=C::from(丁.count())+4*C::from((丁&l.主).count());for(七,冉)in 僣.iter().enumerate(){丢-=冉*C::from((丅&l.七[七]).count());}丢}fn 作(&mut self){let l=self;if l.东.is_some(){return;}if
l.丠==1{if l.举>=傮{l.东=Some(match l.伍(0).cmp(&l.伍(1)){俋=>九::争(0),俌=>九::争(1),俊=>九::但,});return;}l.举+=1;}l.丠=1-l.丠;l.兯(l.丠);}fn 侳(&mut self,丆:&[L]){let l=self;if
l.东.is_some(){return;}let 侢=l.付;for&世 in 丆{if l.儉(世,侢){continue;}l.乒(世);if l.东.is_some(){return;}}l.作();}fn 儉(&self,世:L,侢:Z)->M{let l=self;match 世{L::亡{两,x,y}=>{l.份(x,y).is_none()||两>=侢||l.倚(l.丠,两).is_none()}L::亏{七,x,y}=>{l.份(x,y).is_none()||七==0||七>l.丱.亩()}L::亰{x,y}|L::亖{x,y}=>{l.份(x,y).is_none()}}
}#[inline]fn 份(&self,x:J,y:J)->O<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乵.test(y*Y+x)).then_some(y*Y+x)}fn 倚(&self,一:F,两:Z)->O<F>{self.丅[一].iter().find(|&q|self.仠[q]==两)}#[inline]fn
侫(&self,q:F)->J{if self.七[0].test(q){1}else if self.七[1].test(q){2}else{3}}fn 伢(&self,之:F)->G{let 乢=self.乡&self.丌[之];let 丁=self.丁[之];乢|(丁&(丁&乢).专())}fn
亁(&self,一:F,七:J)->G{let l=self;debug_assert!((1..=3).contains(&七));let 之=1-一;let 丅=l.丅[0]|l.丅[1];let 伪=l.仔();let 円=match 七{1 if l.丱==亗::低=>l.七[1]|l.七[2],1=>丅,2=>l.七[1]|l.七[2],_=>G::T,};let
亁=伪|l.丌[之].丒(円);if 七<3{亁.丒(l.伢(之))}else{亁}}fn 佝(&self,一:F)->[G;3]{let l=self;let 之=1-一;let 丅=l.丅[0]|l.丅[1];let 伪=l.仔();let 丟=l.丌[之];let 伺=l.七[1]|l.七[2];let
再=if l.丱==亗::低{伺}else{丅};let 伢=l.伢(之);let 仧=[(伪|丟.丒(再)).丒(伢),(伪|丟.丒(伺)).丒(伢),伪|丟,];debug_assert!((1..=3u8).all(|七|仧[F::from(七)-1]==l.亁(一,七)));仧}fn 何(&self,一:F,七:J,q:F)->M{let
l=self;let 之=1-一;let 値=l.丅[0].test(q)||l.丅[1].test(q);let 倀=if l.丌[之].test(q){let 伺=l.七[1].test(q)||l.七[2].test(q);let 僱=match 七{1 if l.丱==亗::低=>!伺,1=>!値,2=>!伺,_=>true,};僱&&(七>=3||!l.僵(之,q))}else{l.map.丕.test(q)&&!値&&!l.主.test(q)&&!l.乡.test(q)&&q!=U[0]&&q!=U[1]};debug_assert_eq!(倀,l.亁(一,七).test(q));
倀}fn 僵(&self,之:F,q:F)->M{let l=self;let 伄=|中:F|l.乡.test(中)&&l.丁[之].test(中);l.乡.test(q)||(l.丁[之].test(q)&&l.map.专[0][q].iter().take_while(|&&丄|丄!=亘).any(|&丄|伄(F::from(丄))))}fn
倵(&self,一:F,q:F)->M{let 丁=self.丁[一];丁.test(q)||!(G::乁(q)&丁).is_empty()}fn 伱(&self,一:F)->G{self.丁[一]|self.丁[一].专()}fn 仔(&self)->G{let l=self;let 丅=l.丅[0]|l.丅[1];let
儥=G::q(U[0])|G::q(U[1]);l.map.丕.丒(丅|l.主|l.乡|儥)}fn 乒(&mut self,世:L)->M{let l=self;if l.东.is_some(){return false;}let 一=l.丠;let 仓=match 世{L::亏{七,x,y}=>l.冁(一,七,x,y),L::亡{两,x,y}=>l.儽(一,两,x,y),L::亰{x,y}=>l.佔(一,true,x,y),L::亖{x,y}=>l.佔(一,false,x,y),};let
Some(仓)=仓 else{return false;};match 仓{了::侌=>{}了::例(q)if l.仗=>{l.丁[一]=倡(l.丁[一],l.丌[一],q);}了::佊(q)if l.仗=>{l.丁[一]=倡(l.丁[一],l.丌[一],q);let 丟=l.丁[1-一];l.丁[1-一]=if!丟.test(q){丟}else
if q!=U[1-一]&&儬(丟,q){丟.丒(G::q(q))}else{亚(l.丌[1-一],U[1-一])};}了::例(_)=>l.丁[一]=亚(l.丌[一],U[一]),了::佊(_)=>{l.丁=[亚(l.丌[0],U[0]),亚(l.丌[1],U[1])];}}debug_assert!(!l.仗||l.丁==[亚(l.丌[0],U[0]),亚(l.丌[1],U[1])]);if
matches!(仓,了::佊(_)){l.倆();}else{l.倅(一);}if!l.丌[0].test(U[0]){l.东=Some(九::争(1));}else if!l.丌[1].test(U[1]){l.东=Some(九::争(0));}true}fn 侸(&mut self,业:G){let
l=self;l.丅[0]=l.丅[0].丒(业);l.丅[1]=l.丅[1].丒(业);for 七 in&mut l.七{*七=七.丒(业);}l.亪=l.亪.丒(业);}fn 偢(&mut self,一:F,q:F)->了{let l=self;if(l.丅[0]|l.丅[1]).test(q){l.侸(G::q(q));}debug_assert!(!l.亪.test(q));l.主.clear(q);l.乡.clear(q);let
之=1-一;if l.丌[之].test(q){l.丌[之].clear(q);l.丌[一].严(q);了::佊(q)}else if l.丌[一].test(q){了::侌}else{l.丌[一].严(q);了::例(q)}}fn 冁(&mut self,一:F,七:J,x:J,y:J)->O<了>{let
l=self;if 七==0||七>l.丱.亩(){return None;}let q=l.份(x,y)?;let 上=10*C::from(七);if l.三[一]<上||!l.倵(一,q)||!l.何(一,七,q){return None;}let 仓=l.偢(一,q);l.倿(一,七,q,l.付);l.付=l.付.saturating_add(1);l.三[一]-=上;Some(仓)}fn
倿(&mut self,一:F,七:J,q:F,两:Z){self.丅[一].严(q);self.七[F::from(七)-1].严(q);self.仠[q]=两;}fn 儽(&mut self,一:F,两:Z,x:J,y:J)->O<了>{let l=self;let 且=l.份(x,y)?;let
丑=l.倚(一,两)?;if!l.亪.test(丑){return None;}let 七=l.侫(丑);let 乁=l.map.专[一][丑];if 乁.contains(&(且 as J))&&!l.何(一,七,且){return None;}let mut 丐=l.map.乕(丑,且);let
mut 伨=None;for&丄 in 乁.iter().take_while(|&&丄|丄!=亘){let 丄=F::from(丄);let 乕=l.map.乕(丄,且);if 乕<丐&&l.何(一,七,丄){丐=乕;伨=Some(丄);}}let 伨=伨?;let 仓=l.偢(一,伨);l.丅[一].clear(丑);l.七[F::from(七)-1].clear(丑);l.亪.clear(丑);l.倿(一,七,伨,两);Some(仓)}fn
佔(&mut self,一:F,主:M,x:J,y:J)->O<了>{let l=self;let 侓=if 主{l.丱.佐()}else{l.丱.传()};let q=l.份(x,y)?;let 兇=l.map.丨.test(q);if!侓||l.三[一]<亯||兇!=主||!l.丌[一].test(q)||!l.倵(一,q)||!l.仔().test(q){return
None;}if 主{l.主.严(q);}else{l.乡.严(q);}l.三[一]-=亯;Some(了::侌)}}const 傪:C=1000000000;const 侇:C=0;const 傳:C=1;const 僟:C=2;impl I{fn read(伇:&str,不:&str,丱:亗,举:Z,)->Result<I,乤>{let
mut 丨=K::new();let mut 乊=伇.lines();let 丰=依(&mut 乊,"mine spot count")?;for _ in 0..丰{let[x,y]=仇(伎(&mut 乊,"a mine spot")?,"a mine spot")?;丨.push((余(x)?,余(y)?));}倖(乊,"the initial input")?;let
mut 乊=不.lines();let mut 侦=[0i64;4];for(丏,乭)in 侦.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侱]=仇(伎(&mut 乊,乭)?,乭)?;if 侱.abs()>傪{return
Err(format!("{}: {} is out of range",乭,侱));}*丏=侱;}let mut 乵=G::T;let mut 业=[G::T;2];let mut 丁=[G::T;2];for y in 0..Y{let 仜=伎(&mut 乊,"a map row")?.trim();if
仜.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,仜));}for(x,伻)in 仜.bytes().enumerate(){let q=y*Y+x;match 伻{b'#'=>乵.严(q),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
乿=F::from(伻==b'X'||伻==b'x');业[乿].严(q);if 伻.is_ascii_uppercase(){丁[乿].严(q);}}_=>{return Err(format!("map row {y} has {:?} at {x}",伻 as char))}}}}let 僶=依(&mut
乊,"building count")?;let mut 亐=K::new();for _ in 0..僶{let 仇=仇(伎(&mut 乊,"a building")?,"a building")?;亐.push(仇);}let 俉=依(&mut 乊,"unit count")?;let mut 丅=K::new();for
_ in 0..俉{let 仇=仇(伎(&mut 乊,"a unit")?,"a unit")?;丅.push(仇);}倖(乊,"the turn's input")?;let 债=亐.iter().find(|俼|俼[0]==0&&俼[1]==侇).ok_or("the bot's own HQ is not among the buildings")?;let
倧=侘(债[2],债[3],乵)?;let 一=U.iter().position(|&伆|伆==倧).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倧))?;let mut 偕=G::T;for(x,y)in 丨{if
乵.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}偕.严(y*Y+x);}let 侏=|乿:F|if 乿==0{一}else{1-一};let mut j=I{map:亽::內(乵,偕),丱,丌:[G::T;2],丁:[G::T;2],主:G::T,乡:G::T,丅:[G::T;2],七:[G::T;3],亪:G::T,仠:[0;Q],三:[0;2],丢:[0;2],丠:一,举,付:1,东:None,仗:false,伮:[false;2],};for
乿 in 0..2{let 京=侏(乿);j.丌[京]=业[乿];j.丁[京]=丁[乿];j.三[京]=侦[2*乿];j.丢[京]=侦[2*乿+1];}let mut 倷=G::T;for[京,事,x,y]in 亐{let 乿=偆(京)?;let q=侘(x,y,乵)?;if!业[乿].test(q){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 倷.test(q){return Err(format!("two buildings at ({x}, {y})"));}倷.严(q);match 事{侇 if
q==U[侏(乿)]=>{}侇=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}傳=>j.主.严(q),僟=>j.乡.严(q),_=>return Err(format!("unknown building type {}",事)),}}let
mut 丼=G::T;let mut 佦=0u32;for[京,两,七,x,y]in 丅{let 乿=偆(京)?;let q=侘(x,y,乵)?;if!业[乿].test(q){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
丼.test(q){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 两=Z::try_from(两).map_err(|_|format!("unit id {} is out of range",两))?;if
丼.iter().any(|丙|j.仠[丙]==两){return Err(format!("two units have id {}",两));}丼.严(q);j.丅[侏(乿)].严(q);j.七[七 as F-1].严(q);j.仠[q]=两;佦=佦.max(两);}if!丼.is_empty(){j.付=佦.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佦))?;}j.亪=j.丅[一];j.仗=j.丁==[亚(j.丌[0],U[0]),亚(j.丌[1],U[1])];j.伮=[0,1].map(|一|j.
丢[一]==j.佤(一));Ok(j)}}fn 伎<'a>(乊:&mut Lines<'a>,乭:&str)->Result<&'a str,乤>{乊.next().ok_or_else(||format!("the text ends before {}",乭))}fn 倖(mut 乊:Lines<'_>,乭:&str)->Result<(),乤>{match
乊.find(|乄|!乄.trim().is_empty()){Some(乄)=>Err(format!("extra text after the end of {}: {:?}",乭,乄)),None=>Ok(()),}}fn 仇<const N:F>(乄:&str,乭:&str)->Result<[C;N],乤>{let
mut 亻=乄.split_whitespace();let mut 仢=[0i64;N];for 丏 in&mut 仢{let 亠=亻.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乭,乄))?;*丏=亠.parse().map_err(|_|format!("{}: {:?} is not an integer",乭,亠))?;}if
亻.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乭,乄));}Ok(仢)}fn 依(乊:&mut Lines<'_>,乭:&str)->Result<F,乤>{let[丰]=仇(伎(乊,乭)?,乭)?;F::try_from(丰).ok().filter(|&丰|丰<=Q).ok_or_else(||format!("{}: {} is out of range",乭,丰))}fn
余(丏:C)->Result<F,乤>{F::try_from(丏).ok().filter(|&丏|丏<Y).ok_or_else(||format!("coordinate {} is off the map",丏))}fn 侘(x:C,y:C,乵:G)->Result<F,乤>{let q=余(y)?*Y+余(x)?;if
乵.test(q){return Err(format!("({x}, {y}) is a void cell"));}Ok(q)}fn 偆(京:C)->Result<F,乤>{match 京{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",京)),}}const
傔:C=15;const 債:C=6;const 俭:C=10;const 僉:J=3;const 僘:M=false;const 備:C=0;const fn 佢(一:F)->F{if 一==0{1}else{Q-2}}const fn 俇(乾:M,q:F)->F{if 乾{Q-1-q}else{q}}fn
养(乾:M,业:G)->K<F>{let mut 万:K<F> =业.iter().collect();if 乾{万.reverse();}万}#[derive(Clone,Copy)]struct 丯{乎:C,佘:C,倉:J,侧:C,佡:C,倱:C,佳:J,倈:C,倇:C,住:C,伃:C,伔:C,乐:C,伈:C,仞:C,仂:C,佹:M,佪:M,佢:C,}impl
丯{const fn 乾(&self,一:F)->M{if 一==1{self.佹}else{self.佪}}const 位:丯=丯{乎:3,佘:2,倉:12,侧:4,佡:傔,倱:債,佳:僉,倈:2,倇:2,住:0,伃:0,伔:0,乐:0,伈:0,仞:0,仂:0,佹:僘,佪:false,佢:備,};const
fn 冔(self,伃:C,伔:C,乐:C)->丯{丯{伃,伔,乐,..self}}const fn 冓(self,伈:C,仞:C)->丯{丯{伈,仞,..self}}}fn 佀(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 乱(j:&I,丑:G)->[J;Q]{let mut
乘=[J::MAX;Q];let 丕=j.map().丕;let mut 乞=丑&丕;let mut 丼=乞;let mut d=0u8;while!乞.is_empty(){for q in 乞.iter(){乘[q]=d;}let 丄=(乞.专()&丕).丒(丼);丼|=丄;乞=丄;d=d.saturating_add(1);}乘}fn
儚(j:&I)->J{let 乘=乱(j,j.丗(0));j.丗(1).iter().map(|q|乘[q]).min().unwrap_or(J::MAX)}struct 仑<'a>{也:&'a 丯,丂:F,丟:[J;Q],伕:[J;Q],丽:G,乳:G,串:G,丨:G,丅:G,}impl 仑<'_>{fn
丸<'a>(j:&I,也:&'a 丯)->仑<'a>{let 丂=j.丠();let 主=乱(j,j.丗(丂));let 丟=乱(j,j.丗(1-丂));let 伕=乱(j,G::q(U[1-丂]));let 丽=j.map().丕.丒(j.丗(0)|j.丗(1));let mut 乳=G::T;for
q in 丽.iter(){if 主[q]<=丟[q]{乳.严(q);}}仑{也,丂,丟,伕,丽,乳,串:j.丗(丂),丨:j.map().丨,丅:j.丅(丂),}}fn 丏(&self,q:F)->C{let l=self;let p=l.也;let 乎=C::from((G::q(q).专()&l.丽).count());let
亿=p.倉;let 佘=C::from(亿)-C::from(l.丟[q].min(亿));let 伆=if p.侧>0{C::from(l.伕[q].min(30))/p.侧}else{0};let 丌=C::from((G::q(q).专()&l.串).count());let 乄=if 丌<=1{p.伔}else{0};let
乐=if l.丨.test(q){p.乐}else{0};let 乐=if q==佢(l.丂)&&l.丨.test(q){乐+p.佢}else{乐};let 佸=if 乎==0{p.伈}else{0};let 仞=p.仞*(22-C::from(l.伕[q].min(22)));let 仂=p.仂*C::from((G::q(q).专()&l.丅).count());p.乎*乎+p.佘*佘-伆+p.伃*丌-乄+乐-佸+仞-仂}fn
丐(&self,业:G)->O<F>{let 具=self.也.乾(self.丂);业.iter().max_by_key(|&q|(self.丏(q),伙(俇(具,q))))}fn 供(&mut self,q:F){let l=self;l.丽.clear(q);l.乳.clear(q);l.串.严(q);l.丅.严(q);}}fn
伸(j:&mut I,世:L,万:&mut Vec<L>)->M{let 俱=j.乒(世);if 俱{万.push(世);}俱}fn 丛(j:&mut I,丑:F,乛:F,万:&mut Vec<L>)->M{let Some((两,_))=j.仟(丑)else{return false;};let(x,y)=佀(乛);伸(j,L::亡{两,x,y},万)}fn
冈(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-俭}#[derive(Clone,Copy)]enum 乹{伜,仍{並:J,丅:J},}fn 俈(j:&I,也:&丯,仒:乹)->K<L>{let mut 乙=j.clone();let
mut 不=仑::丸(j,也);let mut 万=K::new();享(&mut 乙,&mut 不,&mut 万);match 仒{乹::伜=>兔(&mut 乙,&mut 不,&mut 万),乹::仍{並,丅}=>{儔(&mut 乙,&mut 不,並,丅,&mut 万)}}万}fn 享(j:&mut
I,不:&mut 仑<'_>,万:&mut Vec<L>){let 丂=不.丂;let mut 仄:K<F> =K::new();loop{let 乃=j.亁(丂,1);let mut 仯:O<(Z,F)> =None;for 丑 in 养(不.也.乾(丂),j.亝()){if 仄.contains(&丑){continue;}let
仈=(G::q(丑).专()&不.丽&乃).count();if 仈==0{仄.push(丑);}else if 仯.is_none_or(|(n,_)|仈<n){仯=Some((仈,丑));}}let Some((_,丑))=仯 else{break;};不.丅.clear(丑);match 不.丐(G::q(丑).专()&不.丽&乃){Some(乛)if
丛(j,丑,乛,万)=>不.供(乛),_=>{不.丅.严(丑);仄.push(丑);}}}for 丑 in 仄{if!j.亝().test(丑){continue;}let 且=[不.乳,不.丽].into_iter().find_map(|业|{业.iter().min_by_key(|&q|{(j.map().乕(丑,q),俇(不.也.乾(丂),q),)})});if
let Some(且)=且{丛(j,丑,且,万);}}}fn 兔(j:&mut I,不:&mut 仑<'_>,万:&mut Vec<L>){let 丂=不.丂;let p=不.也;let h=(p.佡-C::from(j.举())).max(p.倱);let 兼=(C::from(儚(j))-p.倈).max(0)/p.倇.max(1)+p.住;loop{let
三=j.三(丂);let 丅=j.俉(丂)as C;let 仲=C::from(不.乳.count());let q=不.丐(j.伱(丂)&不.丽&j.亁(丂,1));let 偨=冈(h,(仲/(丅+1)).min(兼));let 倁=q.is_some()&&三>=俭&&偨>0;let 倲=4*h-亯;let
乐=倳(j,不);let 僻=乐.is_some()&&三>=亯&&倲>0;if 僻&&(!倁||倲>=偨){let(x,y)=佀(乐.unwrap_or_default());if 伸(j,L::亰{x,y},万){continue;}break;}let Some(q)=q.filter(|_|倁)else{break;};let(x,y)=佀(q);if!伸(j,L::亏{七:1,x,y},万){break;}不.供(q);}}fn
倳(j:&I,不:&仑<'_>)->O<F>{let 丂=不.丂;(j.map().丨&j.丁(丂)&j.仔()).iter().filter(|&乐|不.丟[乐]>不.也.佳).min_by_key(|&乐|{(j.map().乕(U[丂],乐),俇(不.也.乾(丂),乐),)})}fn 儔(j:&mut
I,不:&mut 仑<'_>,並:J,丅:J,万:&mut Vec<L>,){let 丂=不.丂;for _ in 0..並{let Some(乐)=倳(j,不)else{break;};let(x,y)=佀(乐);if!伸(j,L::亰{x,y},万){break;}}for _ in 0..丅{let
Some(q)=不.丐(j.伱(丂)&不.丽&j.亁(丂,1))else{break;};let(x,y)=佀(q);if!伸(j,L::亏{七:1,x,y},万){break;}不.供(q);}}fn 亞(j:&I)->M{if j.东().is_some(){return false;}let 丂=j.丠();let
三=j.三(丂);let 临=仸::丸(j,丂,true);j.丗(1-丂).iter().any(|q|临.上[q]<=三)}#[derive(Clone,Copy)]struct 么{亄:J,仒:乹,}const 俍:J=J::MAX;const 偸:[乹;8]=[乹::伜,乹::仍{並:0,丅:0},乹::仍{並:0,丅:1},乹::仍{並:0,丅:2},乹::仍{並:0,丅:俍,},乹::仍{並:1,丅:0},乹::仍{並:1,丅:1},乹::仍{並:1,丅:俍,},];struct
俓<'a>{丶:&'a[丯],估:丯,乪:么,仃:O<乜>,兣:伞,}impl 俓<'_>{fn 也(&self,丛:么)->&丯{&self.丶[F::from(丛.亄)%self.丶.len()]}fn 丆(&self,j:&I,丛:么)->K<L>{俈(j,self.也(丛),丛.仒)}}fn
侺(j:&I,丂:F)->P{let mut hash:P=0xcbf29ce484222325;let mut 侮=|亠:P|hash=(hash^亠).wrapping_mul(0x0100000001b3);for(典,买)in[j.丗(丂),j.丅(丂),j.並()].into_iter().enumerate(){for
q in 买.iter(){侮(((典 as P)<<8)|q as P);}侮(0xff);}侮(j.三(丂)as P);hash}enum 仐{仺{乬:F,亅:F,丿:仏,佲:Z,},}enum 仦{俥,俏,}struct 亀{亭:仐,丶:K<丯>,估:丯,下:K<么>,佟:K<P>,休:F,丣:Z,伽:仦,伐:M,}impl
亀{fn 丸(亭:仐,丶:K<丯>,估:丯)->亀{亀{亭,丶,估,下:K::new(),佟:K::new(),休:0,丣:0,伽:仦::俥,伐:false,}}fn 冕(mut self,伽:仦)->亀{self.伽=伽;self}fn 兒(&mut self,j:&I)->M{let l=self;let
兪=matches!(l.亭,仐::仺{..});let 兓=!兪&&l.丣>0&&l.休>=l.佟.len();if!l.伐&&(兓||亞(j)){l.伐=true;}!l.伐}fn 両(&mut self){self.伐=true;}fn 不(&mut self,j:&I,仃:O<乜>)->K<L>{let
l=self;if l.丣==0&&matches!(l.亭,仐::仺{..}){let 丂=j.丠();let 僪=match l.伽{仦::俥=>false,仦::俏=>丂==1,};if 僪{let 乾=儼(j,丂);for 也 in l.丶.iter_mut(){if 丂==1{也.佹=乾;}else{也.佪=乾;}}}}let
倏=俓{丶:&l.丶,估:l.估,乪:么{亄:0,仒:乹::伜,},仃,兣:伞::偾,};let 丂=j.丠();let 先=l.佟.get(l.休)==Some(&侺(j,丂));let 儓=matches!(l.亭,仐::仺{佲,..}if 佲>0&&j.举()>=佲);if!先||儓{let first=l.丣==0;l.下=match
l.亭{仐::仺{乬,亅,丿,..}=>{let 丿=&丿;let 乪=僇;let mut 丞=下(j,&l.丶,乪,乬,亅,仃,丿,);丞.resize(乬,乪);丞}};l.佟=match l.亭{仐::仺{..}=>八(j,&l.丶,&l.下),};l.休=0;l.丣+=1;}let 丛=l.下.get(l.休).copied().unwrap_or(倏.乪);l.休+=1;倏.丆(j,丛)}}fn
八(j:&I,丶:&[丯],下:&[么])->K<P>{let 丂=j.丠();let mut 倪=K::with_capacity(下.len());let mut 亮=j.clone();for&丛 in 下{if 亮.东().is_some(){break;}倪.push(侺(&亮,丂));亮=侐(&亮,&丆(&亮,丶,丛));}倪}const
僠:C=3;struct 伞{乬:C,}impl 伞{const 偾:伞=伞{乬:僠};}fn 丞(j:&I,丑:G)->[J;Q]{let 丕=j.map().丕;let mut 乘=[J::MAX;Q];let mut 乞=丑&丕;let mut 丼=乞;let mut d=0u8;while!乞.is_empty(){for
q in 乞.iter(){乘[q]=d;}let 丄=(乞.专()&丕).丒(丼);丼|=丄;乞=丄;d=d.saturating_add(1);}乘}fn 冋(j:&I,一:F)->C{let 串=丞(j,j.丁(一));let 丟=丞(j,j.丁(1-一));j.map().丕.iter().map(|q|match
串[q].cmp(&丟[q]){_ if 串[q]==J::MAX=>0,俌=>2,俊=>1,俋=>0,}).sum()}const 僊:[丯;27]=丶();const 僇:么=么{亄:16,仒:乹::伜,};const fn 丶()->[丯;27]{let 伃=[0,2,4];let 伔=[0,3,6];let
仞=[0,1,2];let mut 万=[丯::位;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 伈=if g>0||t>0{4}else{0};万[i]=丯::位.冔(伃[g],伔[t],0).冓(伈,仞[w]);i+=1;}万}#[derive(Default)]struct
侍{业:C,丢:C,三:C,乲:C,个:C,伾:C,临:C,仳:C,}#[derive(Clone,Copy)]struct 仏{业:C,丢:C,三:C,个:C,乲:C,伾:C,临:C,仳:C,乥:C,侖:M,乌:于,}#[derive(Clone,Copy,PartialEq)]enum 于{俠,俒(侄),侅{亿:C},以(以),俎,}fn
兽(j:&I,一:F)->[J;Q]{let 串=乱(j,G::q(U[一]));let 丟=乱(j,G::q(U[1-一]));let mut 亥=G::T;let mut 乳=G::T;for c in j.map().丕.iter(){if 串[c]==J::MAX||丟[c]==J::MAX{continue;}if
串[c]==丟[c]{亥.严(c);}if 串[c]<=丟[c]{乳.严(c);}}let d=乱(j,亥);let mut 万=[J::MAX;Q];for c in 乳.iter(){万[c]=d[c];}万}fn 僲(j:&I,一:F,亥:&[J;Q])->C{let d=乱(j,j.丁(一));(0..Q).filter(|&c|亥[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亥[c]){俌=>2,俊=>1,俋=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 以{僀,}impl 以{fn 代(self,a:C,b:C,d:C)->C{let 仰=(a-b).abs()/2;match self{以::僀=>a.min(d/2),}}}fn
儗(j:&I,一:F,価:以)->[C;Q]{let 串=乱(j,G::q(U[一]));let 丟=乱(j,G::q(U[1-一]));let d=C::from(串[U[1-一]]);let mut 万=[0;Q];for c in 0..Q{if 串[c]!=J::MAX&&丟[c]!=J::MAX{万[c]=価.代(C::from(串[c]),C::from(丟[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侄{僙(C),}impl 侄{fn 代(self,仰:C)->C{match self{侄::僙(乸)=>(乸-仰).max(0).pow(2),}}}type 佈=[C;4];fn 兤(j:&I,一:F)->[C;Q]{struct 俕{丁:G,伩:[佁;Q],他:[佁;Q],今:[C;Q],个:[C;Q],佼:佁,}fn
使(d:&mut 俕,v:F){d.佼+=1;d.伩[v]=d.佼;d.他[v]=d.佼;d.今[v]=1;for w in(G::q(v).专()&d.丁).iter(){if d.伩[w]==0{使(d,w);d.今[v]+=d.今[w];d.他[v]=d.他[v].min(d.他[w]);if
d.他[w]>=d.伩[v]{d.个[v]+=d.今[w];}}else{d.他[v]=d.他[v].min(d.伩[w]);}}}let mut d=俕{丁:j.丁(一),伩:[0;Q],他:[0;Q],今:[0;Q],个:[0;Q],佼:0,};let 久=U[一];if d.丁.test(久){使(&mut
d,久);}d.个[久]=0;d.个}fn 兦(j:&I,一:F)->侍{let 丁=j.丁(一);let 个=兤(j,一);let 伕=乱(j,G::q(U[1-一]));let mut 万=侍{业:C::from(丁.count()),丢:j.丢(一),三:j.三(一),临:C::MAX,仳:冋(j,一)/2,..侍::default()};for
q in 丁.iter(){if 个[q]>0{万.乲+=1;万.个=万.个.max(个[q]);}if q!=U[一]&&(G::q(q).专()&丁).count()<=1{万.伾+=1;}万.临=万.临.min(C::from(伕[q]));}万}fn 冊(j:&I,一:F,丿:&仏,伯:G)->C{let
伭=C::from((j.丗(一)&伯).count());let s=兦(j,一);let o=丿;o.业*s.业+o.丢*s.丢+o.三*s.三-o.个*s.个-o.乲*s.乲-o.伾*s.伾-o.临*s.临.min(30)+o.仳*s.仳+o.乥*伭}fn 佩(j:&I)->G{伟::伵(j).佩()}fn
儹(j:&I)->G{let 串=乱(j,G::q(U[0]));let 丟=乱(j,G::q(U[1]));let mut 乻=G::T;for c in j.map().丕.iter(){if 串[c]!=J::MAX&&丟[c]!=J::MAX&&串[c].abs_diff(丟[c])<=2{乻.严(c);}}乻}fn
仱(j:&I)->[C;Q]{let a=乱(j,G::q(U[0]));let b=乱(j,G::q(U[1]));let mut 万=[C::MAX;Q];for c in 0..Q{if a[c]!=J::MAX&&b[c]!=J::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
仼{乥:G,乻:G,亄:[C;Q],仱:[C;Q],乞:G,亥:[J;Q],}impl 仼{fn 伵(j:&I,丿:&仏)->仼{let 倭=matches!(丿.乌,于::俠);let mut 亄=[0;Q];if let 于::俒(儅)=丿.乌{for(w,仰)in 亄.iter_mut().zip(仱(j)){*w=if
仰==C::MAX{0}else{儅.代(仰)};}}if let 于::以(価)=丿.乌{亄=儗(j,j.丠(),価);}let(兛,乞)=match 丿.乌{于::侅{..}=>{let r=仱(j);let mut f=G::T;for(c,&仰)in r.iter().enumerate(){if
仰==0{f.严(c);}}(r,f)}_=>([C::MAX;Q],G::T),};仼{亄,仱:兛,乞,亥:if 丿.乌==于::俎{兽(j,j.丠())}else{[J::MAX;Q]},乥:if 丿.乥!=0||倭{伟::伵(j).佩()}else{G::T},乻:if 倭{儹(j)}else{G::T},}}}fn
伉(j:&I,一:F,丿:&仏,乣:仼)->佈{let 伓=冊(j,一,丿,乣.乥);match 丿.乌{于::俒(_)|于::以(_)=>{let 丁=j.丁(一);let 冑:C=丁.iter().map(|c|乣.亄[c]).sum();[C::from(丁.count()),冑,伓,0]}于::侅{亿}=>{let
丁=j.丁(一);let d=乱(j,丁);let 儖:C=乣.乞.iter().map(|c|C::from(d[c]).min(亿)).sum();[C::from(丁.count()),-儖,伓,0]}于::俎=>[C::from(j.丁(一).count()),僲(j,一,&乣.亥),伓,0,],于::俠=>{let
丗=j.丗(一);let 乥=C::from((丗&乣.乥).count());let 乻=C::from((丗&乣.乻).count());match 丿.乌{_=>[C::from(j.丁(一).count()),乥,乻,伓],}}}}fn 侐(j:&I,丆:&[L])->I{let mut 丄=j.clone();丄.侳(丆);if
丄.东().is_none(){丄.侳(&[]);}丄}fn 丆(j:&I,丶:&[丯],丛:么)->K<L>{俈(j,&丶[F::from(丛.亄)%丶.len()],丛.仒,)}fn 偀(j:&I,丶:&[丯],下:&[么],乪:么,乬:F,)->I{let mut 亮=j.clone();for
不 in 0..乬{if 亮.东().is_some(){break;}let 丛=下.get(不).copied().unwrap_or(乪);亮=侐(&亮,&丆(&亮,丶,丛));}亮}fn 兲(j:&I,丶:&[丯],侖:M)->K<(么,K<L>)>{let mut 万:K<(么,K<L>)>
=K::new();for 亄 in 0..丶.len().min(F::from(J::MAX)){for&仒 in&偸{let 丛=么{亄:亄 as J,仒,};let c=丆(j,丶,丛);if!万.iter().any(|(_,丙)|*丙==c){万.push((丛,c));}}}万}fn 僰(j:&I,丶:&[丯],乪:么,乬:F,亅:F,仃:O<乜>,丿:&仏,)->K<么>{let
丂=j.丠();let 伶=||仃.is_some_and(|t|乜::now()>=t);let 乣=仼::伵(j,丿);let 人=|下:&[么]|伉(&偀(j,丶,下,乪,乬),丂,丿,乣);let mut 丐:(佈,K<么>)=(人(&[]),K::new());let mut 乞:K<(I,K<么>)>
=vec![(j.clone(),K::new())];for 儈 in 0..乬{let mut 什:K<(佈,I,K<么>)> =K::new();let mut 丼:HashMap<P,F> =HashMap::new();for(倶,下)in&乞{if 伶(){break;}for(丛,c)in
兲(倶,丶,丿.侖){let 丄=侐(倶,&c);let mut 侚=下.clone();侚.push(丛);let v=伉(&丄,丂,丿,乣);let 伉=侺(&丄,丂);match 丼.get(&伉){Some(&中)if 什[中].0>=v=>{}Some(&中)=>什[中]=(v,丄,侚),None=>{丼.insert(伉,什.len());什.push((v,丄,侚));}}}}if
什.is_empty(){break;}什.sort_by(|a,b|b.0 .cmp(&a.0));什.truncate(亅);let 仅=儈+1==乬||伶();for(i,(_,_,下))in 什.iter().take(if 仅{亅}else{1}).enumerate(){if i>0&&伶(){break;}let
v=人(下);if v>丐.0{丐=(v,下.clone());}}if 仅{break;}乞=什.into_iter().map(|(_,s,p)|(s,p)).collect();}丐.1}fn 下(j:&I,丶:&[丯],乪:么,乬:F,儷:F,仃:O<乜>,丿:&仏,)->K<么>{let 丂=j.丠();let
乣=仼::伵(j,丿);let 人=|下:&[么]|伉(&偀(j,丶,下,乪,乬),丂,丿,乣);let mut 丐:(佈,K<么>)=(人(&[]),K::new());let mut 亅=2;loop{let 丮=僰(j,丶,乪,乬,亅,仃,丿);let v=人(&丮);if v>丐.0{丐=(v,丮);}let
伶=仃.is_some_and(|t|乜::now()>=t);if 伶||(仃.is_none()&&亅>=儷){break;}亅*=2;}丐.1}const 僑:Z=7;fn 倻(一:F,乾:M)->丯{丯{佳:J::MAX,仂:2,佡:18,住:0,佹:乾&&一==1,佪:乾&&一==0,..丯::位}}fn
偉(j:&I,丂:F,乾:M)->C{let mut j=j.clone();let 主=倻(丂,乾);let 丟=倻(1-丂,false);loop{if j.东().is_some()||j.举()>=僑||亞(&j){break;}let 也=if j.丠()==丂{&主}else{&丟};let
丆=俈(&j,也,乹::伜);j.侳(&丆);}let 串=乱(&j,j.丁(丂));let 丙=乱(&j,j.丁(1-丂));let mut 仮=0;for c in j.map().丕.iter(){match 串[c].cmp(&丙[c]){俌=>仮+=1,俋=>仮-=1,俊=>{}}}仮}fn
儼(j:&I,丂:F)->M{偉(j,丂,true)>=偉(j,丂,false)}const 傓:F=4+12;fn 乬(侨:impl BufRead,mut 佮:impl Write,mut 侔:impl FnMut(&str,&str,Z,乜)->乤,)->Result<(),乤>{let mut
乊=信{偅:侨};let Some(first)=乊.乄()?else{return Ok(());};let mut 伇=format!("{first}\n");乊.take(丰(&first,"mine spot count")?,&mut 伇)?;let mut 不=0;loop{let Some(first)=乊.乄()?else{return
Ok(());};let 乑=乜::now();不+=1;let mut 亟=format!("{first}\n");乊.take(傓-1,&mut 亟)?;for 乭 in["building count","unit count"]{let 乄=乊.假()?;let n=丰(&乄,乭)?;亟.push_str(&乄);亟.push('\n');乊.take(n,&mut
亟)?;}let 侔=侔(&伇,&亟,不,乑);writeln!(佮,"{}",侔).and_then(|()|佮.flush()).map_err(|仪|format!("turn {}: cannot write the answer: {}",不,仪))?;}}struct 信<R>{偅:R,}impl<R:BufRead>信<R>{fn
乄(&mut self)->Result<O<乤>,乤>{let mut 乄=乤::new();match self.偅.read_line(&mut 乄){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(乄.trim_end_matches(['\r','\n']).to_string())),Err(仪)=>Err(format!("cannot read input: {}",仪)),}}fn
假(&mut self)->Result<乤,乤>{self.乄()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亟:&mut String)->Result<(),乤>{for
_ in 0..n{亟.push_str(&self.假()?);亟.push('\n');}Ok(())}}fn 丰(乄:&str,乭:&str)->Result<F,乤>{match 乄.trim().parse::<F>(){Ok(n)if n<=傩=>Ok(n),_=>Err(format!("bad {} {:?}",乭,乄)),}}const
傩:F=144;const 僛:C=3;const 傛:C=2;const 傭:F=16;fn 児(j:&I,万:&mut Vec<L>){let 一=j.丠();let mut 亭=俨{s:j.clone(),一,乆:1-一,且:U[1-一],你:U[一],不:j.举(),万,};亭.伹();}struct
俨<'a>{s:I,一:F,乆:F,且:F,你:F,不:Z,万:&'a mut Vec<L>,}fn 侀(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 侯(两:Z,q:F)->L{let(x,y)=侀(q);L::亡{两,x,y}}fn 健(七:J,q:F)->L{let(x,y)=侀(q);L::亏{七,x,y}}impl
俨<'_>{fn 伹(&mut self){let l=self;if l.仕(){return;}l.享();if l.仕(){return;}l.亐();l.冃();}fn 乘(&self,丑:F,乛:F)->C{C::from(self.s.map().乕(丑,乛))}fn 乒(&mut self,世:L)->M{let
书=self.s.乒(世);if 书{self.万.push(世);}书}fn 伖(&self,为:&I)->M{为.东()==Some(九::争(self.一))}fn 仕(&mut self)->M{let l=self;if l.s.东().is_some(){return false;}for
q in l.s.亝().iter(){if l.乘(q,l.且)!=1{continue;}let Some((两,_))=l.s.仟(q)else{continue;};let 世=侯(两,l.且);let mut 为=l.s.clone();if 为.乒(世)&&l.伖(&为){return l.乒(世);}}let
Some(乓)=l.僽()else{return false;};let mut 为=l.s.clone();if!乓.iter().all(|&世|为.乒(世))||!l.伖(&为){return false;}for 世 in 乓{l.乒(世);}true}fn 僽(&self)->O<K<L>>{if
self.兌(){debug_assert!(self.偎().is_none());return None;}self.偎()}fn 兌(&self)->M{let l=self;let 三=l.s.三(l.一);let mut 丫=l.s.丁(l.一);let mut 丞=0;while!丫.test(l.且){丞+=1;let
倢=丫|丫.专();if 10*丞>三||倢==丫{return true;}丫=倢;}false}fn 偎(&self)->O<K<L>>{let l=self;const 俘:C=C::MAX;let 乽=l.s.丱().亩();let 乃:K<G> =(1..=乽).map(|七|l.s.亁(l.一,七)).collect();let
仩=|q:F|{乃.iter().position(|买|买.test(q)).map(|丈|(丈 as J+1,10*(丈 as C+1)))};let 丁=l.s.丁(l.一);let mut 上=[俘;Q];let mut 乂=[F::MAX;Q];let mut 书=[false;Q];for
q in 丁.iter(){上[q]=0;}loop{let mut 丄:O<F> =None;for q in 0..Q{if!书[q]&&上[q]<俘&&丄.is_none_or(|n|上[q]<上[n]){丄=Some(q);}}let Some(q)=丄 else{break;};if 上[q]>l.s.三(l.一){break;}书[q]=true;if
q==l.且{break;}for&乁 in&l.s.map().专[0][q]{if 乁==亘{break;}let 乁=F::from(乁);if 书[乁]||丁.test(乁){continue;}let Some((_,亹))=仩(乁)else{continue;};if 上[q]+亹<上[乁]{上[乁]=上[q]+亹;乂[乁]=q;}}}if
上[l.且]>l.s.三(l.一){return None;}let mut 乓=K::new();let mut q=l.且;while!丁.test(q){let(七,_)=仩(q)?;乓.push(健(七,q));q=乂[q];}乓.reverse();Some(乓)}fn 亵(&self,丬:&I)->C{let(丂,仝)=(self.一,self.乆);let
乂=&self.s;let 丰=|买:G|C::from(买.count());let 丌=丰(丬.丗(丂))-丰(乂.丗(丂));let 佺=丰(乂.丗(仝))-丰(丬.丗(仝));let 儵=丰(乂.丁(仝))-丰(丬.丁(仝));let 佥=乂.伍(仝)-丬.伍(仝);let 並=丰(乂.並()&乂.丗(仝))-丰(丬.並()&丬.丗(仝));12*丌+20*佺+8*(儵-佺).max(0)+5*佥+25*並}fn
偖(&self,q:F)->C{let l=self;let 乐=l.s.map().丨.test(q);if 乐&&l.s.丱().佐()&&!l.s.丗(l.一).test(q){20}else{0}}fn 倗(&self,与:C)->M{let l=self;l.s.丅(l.乆).iter().any(|q|l.乘(q,l.你)<=与)}fn
享(&mut self){let l=self;let mut 丅:K<(C,F)> =l.s.亝().iter().map(|q|(l.乘(q,l.且),q)).collect();丅.sort_unstable();for(亶,q)in 丅{if l.s.东().is_some(){return;}let
Some((两,七))=l.s.仟(q)else{continue;};let 乃=l.s.亁(l.一,七);let 乁=l.s.map().专[l.一][q];let mut 丐:O<(C,F)> =None;for&丄 in 乁.iter().take_while(|&&丄|丄!=亘){let 丄=F::from(丄);if!乃.test(丄){continue;}let
mut 为=l.s.clone();if!为.乒(侯(两,丄)){continue;}let 丏=if l.伖(&为){100000}else{l.亵(&为)+10*(亶-l.乘(丄,l.且))+l.偖(丄)};if 丐.is_none_or(|(乸,_)|丏>乸){丐=Some((丏,丄));}}if
let Some((丏,丄))=丐{if 丏>0{l.乒(侯(两,丄));}}}}fn 亐(&mut self){let l=self;if l.s.东().is_some(){return;}if l.倗(僛){l.兿();}else{l.並();}}fn 兿(&mut self){let l=self;if!l.s.丱().传()||l.s.三(l.一)<亯{return;}let
乁=l.s.map().专[l.一][l.你];let 业:K<F> =乁.iter().take_while(|&&q|q!=亘).map(|&q|F::from(q)).collect();let 主=l.s.丗(l.一);if 业.iter().any(|&q|主.test(q)&&l.s.乢().test(q)){return;}for
q in 业{let(x,y)=侀(q);if l.乒(L::亖{x,y}){return;}}}fn 並(&mut self){let l=self;if!l.s.丱().佐(){return;}while l.s.三(l.一)>=亯{let 丽=l.s.map().丨&l.s.丗(l.一)&l.s.丁(l.一)&l.s.仔();let
Some(q)=丽.iter().min_by_key(|&q|(l.乘(q,l.你),q))else{return;};let(x,y)=侀(q);if!l.乒(L::亰{x,y}){return;}}}fn 冃(&mut self){let l=self;let 偈=if l.不<=3{0}else{5};for
_ in 0..傭{if l.s.东().is_some(){return;}let 三=l.s.三(l.一);if 三<10{return;}let 儨=l.倗(傛);let 丫=l.s.伱(l.一);let mut 丐:O<(C,L)> =None;let mut 侼:O<(C,L)> =None;let
mut 俹=G::T;for 七 in 1..=l.s.丱().亩(){let 乃=l.s.亁(l.一,七);let 仈=(丫&乃).丒(俹);俹=乃;let 亹=10*C::from(七);if 亹>三{continue;}for q in 仈.iter(){let 世=健(七,q);let mut
为=l.s.clone();if!为.乒(世){continue;}let 丷=为.三(l.一);let 丢=为.丢(l.一);let 佥=l.s.伍(l.乆)-为.伍(l.乆);let 僨=if 佥>0&&儨{丷+丢>=0}else{丢>=0&&(丷>=偈||佥>0)};if!僨{continue;}let
亵=l.亵(&为);let 丏=亵+l.偖(q)-6*l.乘(q,l.且)-10*(C::from(七)-1);if 亵>0{if 丐.is_none_or(|(乸,_)|丏>乸){丐=Some((丏,世));}}else if 丢>=3&&丷>=偈+10&&七==1{if 侼.is_none_or(|(乸,_)|丏>乸){侼=Some((丏,世));}}}}let
Some((_,世))=丐.or(侼)else{return;};if!l.乒(世){return;}}}}fn 償(j:&I,万:&mut Vec<L>){万.clear();児(j,万);}const 乮:C=C::MAX;const 催:F=8;struct 仸{上:[C;Q],乂:[J;Q],}fn
佚(j:&I,一:F,享:M,且:F)->C{倊(j,一,亍(j,一,享),且)}fn 倊(j:&I,一:F,亍:G,且:F)->C{let mut 上=乮;企(j,一,亍,|丛,丸|{if 丸.test(且){上=10*丛 as C;}上!=乮});上}fn 個(j:&I,一:F,亍:G,且:F,与:C,)->C{let
mut 上=乮;企(j,一,亍,|丛,丸|{if 10*丛 as C>与{return true;}if 丸.test(且){上=10*丛 as C;}上!=乮});上}fn 兕(j:&I,一:F,亍:G,丩:C,且:F,与:C,)->(G,C){let mut 亞=G::T;let mut 上=乮;企(j,一,亍,|丛,丸|{let
中=10*丛 as C;if 中>丩&&(中>与||上!=乮){return true;}if 中<=丩{亞|=丸;}if 中<=与&&上==乮&&丸.test(且){上=中;}上!=乮&&中+10>丩});(亞.丒(j.丁(一)),上)}fn 倌(j:&I,一:F,享:M,且:F,与:C,)->C{個(j,一,亍(j,一,享),且,与)}fn
兖(j:&I,一:F,亍:G,丩:C)->G{let mut 亞=G::T;企(j,一,亍,|丛,丸|{if 10*丛 as C>丩{return true;}亞|=丸;false});亞.丒(j.丁(一))}fn 僿(j:&I,一:F,亍:G)->[C;Q]{let mut 仨=[乮;Q];企(j,一,亍,|丛,丸|{for
q in 丸.iter(){仨[q]=10*丛 as C;}false});仨}fn 儘(j:&I,一:F,互:F,与:C)->O<F>{const 俟:F=40;if 与/10>=俟 as C{let 临=仸::丸(j,一,false);if 临.上[互]==乮||临.上[互]>与{return None;}return
临.path(互).first().copied();}let mut 倬=[G::T;俟];let mut 丮=None;企(j,一,G::T,|丛,丸|{if 10*丛 as C>与{return true;}倬[丛]=丸;if 丸.test(互){丮=Some(丛);}丮.is_some()});let
mut 丞=丮?;let mut q=互;while 丞>0{let 亹=F::from(倮(j,一,q)?);let 乂=丞.checked_sub(亹)?;if 乂==0{return Some(q);}q=(G::乁(q)&倬[乂]).iter().next()?;丞=乂;}None}fn 亍(j:&I,一:F,享:M)->G{if
享&&一==j.丠(){j.亝()}else{G::T}}fn 企(j:&I,一:F,亍:G,mut 使:impl FnMut(F,G)->M,){let 乽=j.丱().亩();let mut 仩=[G::T;3];let mut 亁=[G::T;3];let mut 丼=G::T;let 伥=j.佝(一);for
七 in 1..=乽{let 买=伥[F::from(七)-1];亁[F::from(七)-1]=买;仩[F::from(七)-1]=买.丒(丼);丼|=买;}let mut 乎=[j.丁(一),G::T,G::T,G::T];let 儾=亍&j.丅(一);for 七 in 1..=乽{let 兺=儾&j.仡(七);乎[0]|=兺.专()&亁[F::from(七)-1];}let[mut
乨,mut 佭,mut 佾,mut 俄]=乎;let mut 书=G::T;for 丛 in 0..{let 丸=乨.丒(书);if 使(丛,丸){return;}书|=丸;let 丄=丸.专().丒(书);佭|=丄&仩[0];佾|=丄&仩[1];俄|=丄&仩[2];(乨,佭,佾,俄)=(佭,佾,俄,G::T);if
丸.is_empty()&&乨.丒(书).is_empty()&&佭.丒(书).is_empty()&&佾.丒(书).is_empty(){break;}}}impl 仸{fn 丸(j:&I,一:F,享:M)->仸{let 乽=F::from(j.丱().亩());let mut 乃=[G::T;3];let
伥=j.佝(一);乃[..乽].copy_from_slice(&伥[..乽]);let 丁=j.丁(一);let 专=&j.map().专[0];let mut 上=[乮;Q];let mut 乂=[亘;Q];let mut 乎=[G::T;4];for q in 丁.iter(){上[q]=0;}乎[0]=丁;if
享&&一==j.丠(){for 丑 in j.亝().iter(){let Some(七)=j.冇(丑)else{continue;};let 丞=G::q(丑).专()&乃[F::from(七)-1];for q in 丞.iter(){上[q]=0;}乎[0]|=丞;}}let mut 偐=G::T;let
mut 丷=乎[0].count();let mut 丛=0;while 丷>0{let 亶=乎[丛%4];乎[丛%4]=G::T;for q in 亶.iter(){丷-=1;偐.严(q);for&丄 in&专[q]{if 丄==亘{break;}let 丄=F::from(丄);if 偐.test(丄)||丁.test(丄){continue;}let
Some(七)=乃[..乽].iter().position(|买|买.test(丄))else{continue;};let 俆=上[q]+10*(七 as C+1);if 俆<上[丄]{if 上[丄]==乮{丷+=1;}else{乎[(上[丄]/10)as F%4].clear(丄);}乎[(俆/10)as
F%4].严(丄);上[丄]=俆;乂[丄]=q as J;}}}丛+=1;}仸{上,乂}}fn path(&self,且:F)->K<F>{let mut path=K::new();if 且>=Q||self.上[且]==乮{return path;}let mut q=且;while self.乂[q]!=亘{path.push(q);q=F::from(self.乂[q]);}path.reverse();path}}struct
佄{丆:K<L>,上:C,}fn 倮(j:&I,一:F,q:F)->O<J>{(1..=j.丱().亩()).find(|&七|j.何(一,七,q))}fn 党(乙:&mut I,丂:F,互:F,丩:C,丆:&mut Vec<L>,亃:&mut i64,)->M{loop{if 乙.东()==Some(九::争(丂)){return
true;}if 乙.丗(丂).test(互)&&乙.丁(丂).test(互){return true;}let Some(q)=儘(乙,丂,互,丩-*亃)else{return false;};let Some(七)=倮(乙,丂,q)else{return false;};let 世=L::亏{七,x:(q%Y)as
J,y:(q/Y)as J,};if!乙.乒(世){return false;}*亃+=10*C::from(七);丆.push(世);}}fn 俶(j:&I,丂:F,儞:&[F],丩:C)->O<佄>{let mut 乙=j.clone();let mut 丆=K::new();let mut 亃=0;for&互
in 儞{if!党(&mut 乙,丂,互,丩,&mut 丆,&mut 亃){return None;}}(亃<=丩).then_some(佄{丆,上:亃,})}fn 冄(j:&I,丂:F,且:F)->C{let 丕=j.map().丕;let 丗=j.丗(丂)&丕;let 佗=|mut 义:G|loop{let
丄=义|(义.专()&丗);if 丄==义{return 义;}义=丄;};let mut 义=佗(j.丁(丂));let mut 丞=0;while!义.test(且){let 丸=义.专().丒(义)&丕;if 丸.is_empty(){return C::MAX/20;}义=佗(义|丸);丞+=1;}丞}fn
侙(j:&I,且:F,丩:C)->O<佄>{if 丩<0||j.东().is_some()||且>=Q||j.map().乵.test(且){return None;}let 丂=j.丠();if j.丗(丂).test(且)&&j.丁(丂).test(且){return Some(佄{丆:K::new(),上:0,});}if
10*冄(j,丂,且)>丩{return None;}let mut 丐=俶(j,丂,&[且],丩);let first=仸::丸(j,丂,false);let mut 乢:K<F> =(j.乢()&j.丗(1-丂)).iter().filter(|&乡|乡!=且&&first.上[乡]!=乮).collect();乢.sort_by_key(|&乡|(j.map().乕(乡,且),乡));乢.truncate(催);for
乡 in 乢{if let Some(乓)=俶(j,丂,&[乡,且],丩){if 丐.as_ref().is_none_or(|乸|乓.上<乸.上){丐=Some(乓);}}}丐}const 傫:F=20000;#[derive(Clone)]struct 仵{丆:K<L>,上:C,业:C,丅:C,亐:C,丢:C,丘:C,}#[derive(Default)]struct
來(P);impl std::hash::Hasher for 來{fn finish(&self)->P{self.0^(self.0>>29)}fn write(&mut self,價:&[J]){let mut 亻=價.chunks_exact(8);for 亠 in&mut 亻{let mut
倕=[0u8;8];倕.copy_from_slice(亠);self.write_u64(P::from_le_bytes(倕));}for&僸 in 亻.remainder(){self.write_u64(P::from(僸));}}fn write_u64(&mut self,亠:P){self.0=(self.0
.rotate_left(5)^亠).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,亠:F){self.write_u64(亠 as P);}}struct 侈{业:C,丅:C,亐:C,}fn 倦(j:&I,一:F)->侈{let
丁=j.丁(一);let 丅=j.丅(一)&丁;let 丏=偧(j,丅);侈{业:C::from(丁.count()),丅:丏,亐:C::from(((j.並()|j.乢())&丁).count()),}}struct 俫{丂:F,众:G,乂:侈,丢:C,亨:F,丩:C,伏:F,path:K<L>,丮:K<仵>,index:HashMap<伛,F,BuildHasherDefault<來>>,}type
伛=[P;3];fn 冒(mut 亷:伛,q:F)->伛{亷[q/64]|=1<<(q%64);亷}impl 俫{fn 倒(&mut self,乙:&I,仅:O<F>,佺:伛,上:C,)->M{let l=self;let 丂=l.丂;let 仈=match 仅{None=>乙.伱(丂),Some(q)=>G::乁(q),}&l.众;let
仈=仈.丒(乙.丗(丂));let mut 乃=[G::T;3];let 乽=F::from(乙.丱().亩());乃[..乽].copy_from_slice(&乙.佝(丂)[..乽]);for q in 仈.iter(){let 乽=F::from(乙.丱().亩());let Some(丈)=乃[..乽].iter().position(|买|买.test(q))else{continue;};let
七=丈 as J+1;let 亹=10*C::from(七);if 上+亹>l.丩{continue;}if l.伏>=傫{return false;}l.伏+=1;let mut 丄=乙.clone();let 世=L::亏{七,x:(q%Y)as J,y:(q/Y)as J,};if!丄.乒(世){continue;}l.path.push(世);let
严=冒(佺,q);l.兗(&丄,严,上+亹);let 儇=l.path.len()<l.亨&&丄.东().is_none();let 儜=!儇||l.倒(&丄,Some(q),严,上+亹);l.path.pop();if!儜{return false;}}true}fn 兗(&mut self,丬:&I,严:伛,上:C){let
l=self;let 亸=1-l.丂;let 乨=倦(丬,亸);let 业=l.乂.业-乨.业;let 丅=l.乂.丅-乨.丅;if 业<=0&&丅<=0{return;}let 亐=l.乂.亐-乨.亐;let 丢=丬.丢(l.丂)-l.丢;let 冖=丬.东()==Some(九::争(l.丂));let
丘=if 冖{C::MAX/2}else{3*业+丅+10*亐+2*丢-上};if let Some(&中)=l.index.get(&严){if 上>=l.丮[中].上{return;}}let 个=仵{丆:l.path.clone(),上,业,丅,亐,丢,丘,};match l.index.get(&严){Some(&中)=>l.丮[中]=个,None=>{l.index.insert(严,l.丮.len());l.丮.push(个);}}}}fn
儀(j:&I,亨:F,丩:C,与:F)->K<仵>{丹(j,亨,丩,与).0}fn 丹(j:&I,亨:F,丩:C,与:F)->(K<仵>,F){if j.东().is_some()||亨==0||与==0{return(K::new(),0);}let 丂=j.丠();let 亸=1-丂;let mut
伹=俫{丂,众:j.丗(亸)|j.丗(亸).专(),乂:倦(j,亸),丢:j.丢(丂),亨,丩,伏:0,path:K::new(),丮:K::new(),index:HashMap::default(),};伹.倒(j,None,[0;3],0);let 伏=伹.伏;let mut 丮=伹.丮;丮.sort_by(|a,b|b.丘.cmp(&a.丘).then(a.上.cmp(&b.上)));丮.truncate(与);(丮,伏)}const
亾:C=1000000;const 侊:C=200;fn 偓(j:&I,一:F)->[C;5]{let 丁=j.丁(一);侻(j,一,侬(j,j.丅(一)&丁))}fn 侻(j:&I,一:F,乼:[C;3])->[C;5]{let 丁=j.丁(一);[j.三(一),3*j.丢(一),4*C::from(丁.count()),10*乼[0]+20*乼[1]+30*乼[2],10*C::from((j.乢()&丁).count()),]}fn
侬(j:&I,业:G)->[C;3]{[1,2,3].map(|七|C::from((业&j.仡(七)).count()))}fn 偧(j:&I,业:G)->C{let 乼=侬(j,业);10*乼[0]+20*乼[1]+30*乼[2]}fn 倰(j:&I,一:F,乷:G)->C{let 与=j.三(一)+j.丢(一)+侊;倜(j,一,個(j,一,乷,U[1-一],与),)}fn
倯(j:&I,一:F,乷:G)->(C,G){let 丩=j.三(一)+j.丢(一);let(临,上)=兕(j,一,乷,丩,U[1-一],丩+侊,);(倜(j,一,上),临)}fn 倜(j:&I,一:F,上:C)->C{if 上==乮{return C::MIN;}j.三(一)+j.丢(一)-上}fn
佰(伌:C)->C{伌.clamp(-侊,0)}fn 儒(j:&I,一:F,乷:[G;2],)->(C,[C;2]){let 丙=1-一;儑(j,一,||{[倰(j,一,乷[0]),倰(j,丙,乷[1]),]})}fn 儸(j:&I,一:F,且:F)->M{let 丌=j.丗(一);let 三=j.三(一)+C::from(丌.count())+4*C::from((丌&j.並()).count());let
丞=三.max(0)/10;let 亙=亙(且);if 丞+1>=亙.len()as C{return true;}let 丞=丞 as F;!(丌&亙[丞]).is_empty()||!(j.丅(一)&亙[丞+1]).is_empty()}fn 僼(j:&I,一:F)->M{if 一!=j.丠()||j.东().is_some(){return
false;}let 且=U[1-一];let 三=j.三(一);let 丞=三.max(0)/10;let 亙=亙(且);if 丞+1<亙.len()as C{let 丞=丞 as F;if(j.丗(一)&亙[丞]).is_empty()&&(j.丅(一)&亙[丞+1]).is_empty(){return
false;}}倌(j,一,true,且,三)!=乮}fn 亙(且:F)->&'static[G;2*Y-1]{static 偳:冘<[[G;2*Y-1];2]> =冘::new();let 仧=偳.get_or_init(||{let mut 万=[[G::T;2*Y-1];2];for(一,亙)in
万.iter_mut().enumerate(){let(儦,儧)=(U[一]%Y,U[一]/Y);for q in 0..Q{let d=(q%Y).abs_diff(儦)+(q/Y).abs_diff(儧);for 僯 in 亙.iter_mut().skip(d){僯.严(q);}}}万});&仧[F::from(且!=U[0])]}fn
儑(j:&I,一:F,亜:impl FnOnce()->[C;2],)->(C,[C;2]){let 仙=[偓(j,一),偓(j,1-一)];倘(j,一,&仙,亜)}fn 倘(j:&I,一:F,仙:&[[C;5];2],亜:impl FnOnce()->[C;2],)->(C,[C;2]){let 丙=1-一;match
j.东(){Some(九::争(伿))=>{return(if 伿==一{亾}else{-亾},[0,0])}Some(九::但)=>return(0,[0,0]),None=>{}}let mut 丘=仙[0].iter().sum::<C>()-仙[1].iter().sum::<C>();if
一==j.丠()&&儸(j,丙,U[一]){let mut 丄=j.clone();丄.作();if 丄.东().is_none()&&倌(&丄,丙,true,U[一],丄.三(丙))!=乮{丘-=亾/2;}}let 亜=亜();(丘+佰(亜[0])-佰(亜[1]),亜)}
