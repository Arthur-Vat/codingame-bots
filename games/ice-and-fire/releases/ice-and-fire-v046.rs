// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type K=u8;type 佌=u16;type Z=u32;type Q=u64;type 传=u128;type 什=i32;type C=i64;type 乺=f64;type O=bool;type 乨=String;type 也=Instant;type J<T>=Vec<T>;type
M<T>=Option<T>;use std::cell::RefCell as 仓;use std::cmp::Ordering::Equal as 俙;use std::cmp::Ordering::Greater as 俚;use std::cmp::Ordering::Less as 俛;use
std::cmp::Reverse as 伡;use std::env::var as 冸;use std::sync::OnceLock as 冹;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const
傦:O=true;fn 儺(j:&I,一:F,俓:C,为:G,乕:C)->O{let 丂=j.丟();let 丷=1-丂;let 债=傦&&乕<=j.三(丷)+2*j.丢(丷).max(0);let 伟=G::一(一)|G::一(一).且();if!债&&(伟&为).is_empty(){return
false;}let(x,y)=亙(一);let mut 丱=j.clone();if!丱.乔(L::亚{x,y}){return false;}if 俒(&丱,丂)<俓{return true;}债&&佣(&丱,丷,false,U[丂])>乕}const 僐:K=2;const 僥:K=1;const
傕:K=2;const 傌:O=false;fn 健(j:&I,丷:F)->[C;T]{儔(j,丷,乭(j,丷))}fn 倠(丫:G,仱:&[C;T])->G{let 亇=丫.iter().map(|一|仱[一]).max();let mut 丑=G::P;for 一 in 丫.iter(){if Some(仱[一])==亇{丑.丨(一);}}丑}fn
儛(j:&I,丂:F,兎:G,一:F)->O{let 伺=!j.丙(丂).test(一)&&!j.丙(1-丂).test(一);伺&&(G::一(一).且()&兎.不(j.丙(丂))).is_empty()}const 俲:F=4;const 例:F=5;#[derive(Clone)]enum 乂{仾(L),仕(J<L>),}impl
乂{fn 丆(&self)->&[L]{match self{乂::仾(丘)=>std::slice::from_ref(丘),乂::仕(丆)=>丆,}}}fn 亙(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 儳(j:&I,万:&mut Vec<乂>){侭(j,万,Some((例,俲)));}fn
侭(j:&I,万:&mut Vec<乂>,侸:M<(F,F)>){万.clear();if j.丝().is_some(){return;}let 丂=j.丟();let 亁=j.丸().亮();let mut 乆=[G::P;4];let 伬=j.佦(丂);for 七 in 1..=亁{乆[F::from(七)]=伬[F::from(七)-1];}for
丒 in j.亢().iter(){let Some((並,七))=j.仩(丒)else{continue;};let 丞=G::一(丒).且()&乆[F::from(七)];for 乞 in 丞.iter(){let(x,y)=亙(乞);万.push(乂::仾(L::亦{並,x,y}));}}let
三=j.三(丂);let 丁=j.丁(丂);let 丯=j.伹(丂);let 冠=match 僐{0=>丯,1=>{let 伫=j.map().丗.不(丁).且()&丁;丯.不(丁)|伫}_=>丯.不(丁),};for 七 in 1..=亁{let 丌=10*C::from(七);if 三<丌{break;}let
mut 丕=冠&乆[F::from(七)];for 児 in 1..七{丕=丕.不(乆[F::from(児)]);}let 冊=傌&&七==1&&j.乀()>=伥;for 一 in 丕.iter(){if 冊&&儛(j,丂,乆[1],一){continue;}let(x,y)=亙(一);万.push(乂::仾(L::井{七,x,y}));}}if
三>=亵{let 乃=j.丙(丂)&丯&j.仜();if j.丸().佛(){let mut 丫=乃&j.map().丫;if 丫.count()>=2{丫=倠(丫,&健(j,1-丂));}for 一 in 丫.iter(){let(x,y)=亙(一);万.push(乂::仾(L::亶{x,y}));}}if
j.丸().伩(){let 伫=j.map().丗.不(j.丙(丂)).且();let 丕=(乃&伫).不(j.map().丫);let 为=为(j,1-丂);let 俓=C::from((为&j.丁(丂)).count());let 乕=佣(j,1-丂,false,U[丂]);let 乐={G::P};for
一 in 丕.iter().filter(|&一|{let 伟=G::一(一)|G::一(一).且();!(伟&乐).is_empty()||儺(j,一,俓,为,乕)}){let(x,y)=亙(一);万.push(乂::仾(L::亚{x,y}));}}}let 儹=match 僥{1=>亵,2=>10,_=>C::MAX,};if
三>=儹{let 为=为(j,1-丂);let 伺=j.map().丗.不(j.丙(丂)|j.丙(1-丂));for 丒 in(j.亢()&为).iter(){let Some((並,七))=j.仩(丒)else{continue;};let 丞=G::一(丒).且()&乆[F::from(七)]&伺;let(侫,侬)=亙(丒);let
伍={if j.map().丫.test(丒){continue;}L::亚{x:侫,y:侬}};for 乞 in 丞.iter(){let(x,y)=亙(乞);万.push(乂::仕(vec![L::亦{並,x,y},伍]));}}}if 三>=亵&&j.丸().伩(){儬(j,&乆,万);}if
let Some((侴,丐))=侸{for 丮 in 倣(j,侴,三,丐){if 丮.丆.len()>1{万.push(乂::仕(丮.丆));}}}if let Some(乕)=価(j,U[1-丂],三){if 乕.丆.len()>1{万.push(乂::仕(乕.丆));}}}fn 儬(j:&I,乆:&[G;4],万:&mut
Vec<乂>){let 丂=j.丟();let 丷=1-丂;let 为=为(j,丷);let 丣=j.丙(丂);let 专=j.丙(丷);let 伫=专.且();let 丫=j.map().丫;for 丒 in(j.亢()&为&j.丁(丂)).iter(){if 丫.test(丒){continue;}let
Some((並,七))=j.仩(丒)else{continue;};let 儂=j.map().乗(丒,U[丷]);let 丞=G::一(丒).且()&乆[F::from(七)];let(侫,侬)=亙(丒);for 乞 in 丞.iter(){let 供=match 傕{1=>丣.test(乞)&&j.map().乗(乞,U[丷])>儂,2=>丣.test(乞)&&伫.test(乞),_=>丣.test(乞)||(专.test(乞)&&乞!=U[丷]),};if!供{continue;}let(x,y)=亙(乞);万.push(乂::仕(vec![L::亦{並,x,y},L::亚{x:侫,y:
侬},]));}}}const 俽:F=1<<10;const 侖:F=40;type 傔=([Q;侖],J<仼>);thread_local!{static 俟:RefCell<J<M<傔>>> =RefCell::new(vec![None;俽]);}fn 倣(j:&I,亭:F,中:C,丐:F)->J<仼>{let(亼,hash)=亼(j,亭,中,丐);let
乤=(hash as F)&(俽-1);let 仉=俟.with(|c|match&c.borrow()[乤]{Some((k,丳))if*k==亼=>Some(丳.clone()),_=>None,});if let Some(丳)=仉{return 丳;}let 丳=儗(j,亭,中,丐);俟.with(|c|c.borrow_mut()[乤]=Some((亼,丳.clone())));丳}fn
亼(j:&I,亭:F,中:C,丐:F)->([Q;侖],Q){let 丂=j.丟();let 亽=1-丂;let 偩=j.丅(丂).不(j.丁(丂));let 亩=j.丅(亽)|偩;let mut k=[0u64;侖];let mut i=0;let mut 乣=|b:G|{k[i..i+3].copy_from_slice(&b.亿());i+=3;};乣(j.丙(亽));乣(j.丁(亽));乣(j.丅(亽));for
七 in 1..=3u8{乣(j.仐(七)&亩);}乣(j.丩());乣(j.书());乣(j.丙(丂));乣(j.丁(丂));乣(偩);乣(j.map().丗);k[36]=j.三(丂)as Q;k[37]=j.丢(丂)as Q;k[38]=中 as Q;let 丝=match j.丝(){None=>0,Some(习::佑)=>1,Some(习::于(佊))=>2+佊
as Q,};k[39]=丂 as Q|(j.丸()as Q)<<2|丝<<8|(亭 as Q)<<16|(丐 as Q)<<32;let mut h:Q=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
伥:Z=8;const 俴:K=2;const 僱:C=6;fn 冘(j:&I,q:F,丣:G,专:G)->C{let(专,丣)=(C::from(专.count()),C::from(丣.count()));{return 僱*(专-丣)/4;}}fn 兇(j:&I,q:F,乭:&[G;2],佃:&[G;2],)->C{{return
0;}}fn 乭(j:&I,q:F)->G{侻(j,q,俴)}fn 侻(j:&I,q:F,丒:K)->G{let mut 乭=G::P;if 丒>3{return 乭;}for 七 in 丒.max(1)..=3{乭|=j.仐(七);}乭&j.丅(q)&j.丁(q)}fn 为(j:&I,举:F)->G{let
中=j.三(举)+j.丢(举);共(j,举,乭(j,举),中)}fn 了(j:&I,q:F)->G{为(j,1-q)&j.丁(q)}fn 俒(j:&I,q:F)->C{C::from(了(j,q).count())}const 俳:C=3;fn 兕(丕:C)->C{丕/俳}const 僂:C=60;fn
丩(j:&I,q:F,了:G)->C{let 丁=j.丁(q);let 仰=j.丩()&丁;let safe=C::from(仰.不(了).count());let 乐=C::from((仰&了).count());let 丕=C::from(丁.count());let 倍=if j.乀()<=傑{丕/傐+傏}else{兕(丕)};倍*safe+倍*僂*乐/100}fn
偬(j:&I,q:F)->C{{return 0;}}const 傑:Z=15;const 傏:C=4;const 傐:C=俳;const 僟:C=2;const 僠:K=2;fn 偶(j:&I,q:F)->C{let 丁=j.丁(q);let 丷={j.丁(1-q)};let 丈=俉(丁,丷,q,倂);let
仉=倁.with(|乻|{let 乤=&乻.borrow()[丈];(乤.0==丁&&乤.1==丷&&乤.2==q as K+1).then_some(乤.3)});if let Some(下)=仉{return 下;}let 下={冯(j,q,丁,丷)};倁.with(|乻|乻.borrow_mut()[丈]=(丁,丷,q
as K+1,下));下}fn 俉(丁:G,丛:G,q:F,円:F)->F{let[a,b,c]=丁.亿();let[e,f,g]=丛.亿();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^q
as Q).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;(hash as F)&(円-1)}fn 冯(j:&I,q:F,丁:G,丷:G)->C{let 丬=U[q];if!丁.test(丬){return 0;}let 丮=佁(丁).不(G::一(丬));if
丮.is_empty(){return 0;}let 丗=j.map().丗;let mut 丯=丷&丗;for _ in 0..僠{丯=(丯|丯.且())&丗;}let 乶=丮&丯;if 乶.is_empty(){return 0;}let 丈=俉(丁,乶,q,修);let 仉=俭.with(|乻|{let
乤=&乻.borrow()[丈];(乤.0==丁&&乤.1==乶&&乤.2==q as K+1).then_some(乤.3)});if let Some(下)=仉{return 下;}let 下=偷(丁,丬,乶);debug_assert_eq!(下,冰(丁,丬,丯));俭.with(|乻|乻.borrow_mut()[丈]=(丁,乶,q
as K+1,下));下}const 倂:F=1<<15;const 修:F=1<<12;thread_local!{static 倁:仓<J<(G,G,K,C)>> =仓::new(vec![(G::P,G::P,0,0);倂]);static 俭:仓<J<(G,G,K,C)>> =仓::new(vec![(G::P,G::P,0,0);修]);}fn
佁(丁:G)->G{let n=丁.佅();let s=丁.但();let e=丁.俅();let w=丁.俆();let 兛=e.佅();let 兞=w.佅();let 兾=e.但();let 冓=w.但();let 兄=[n&兛&e,e&兾&s,s&冓&w,w&兞&n];let 仒=|a:G,b:G|(a|b).不(a&b);let
倆=|[a,b,c,d]:[G;4]|{let(停,倐)=(仒(a,b),a&b);let(偝,倒)=(仒(c,d),c&d);let t=停&偝;let 們=仒(倐,倒);(仒(停,偝),仒(們,t),(倐&倒)|(t&們))};let(儻,倵,儼)=倆([n,e,s,w]);let(儡,倧,儢)=倆(兄);let
倊=儡.不(儻);let 偼=仒(倵,倧);let 儘=仒(偼,倊);let 儃=倧.不(倵)|倊.不(偼);let 儙=仒(仒(儼,儢),儃);丁&(儘|儙)}fn 冰(丁:G,丬:F,丯:G)->C{if!丁.test(丬){return 0;}let 丧=(佁(丁)&丯).不(G::一(丬));let
下=偷(丁,丬,丧);debug_assert_eq!(下,冱(丁,丬,丯));下}fn 偷(丁:G,丬:F,mut 丧:G)->C{if!丁.test(丬){return 0;}let 乙=丁.count();let mut 乶=0i64;let mut 亇=0i64;let mut 倅=|严:G|{let
丮=C::from(乙-1-严.count());if 丮>0{乶+=4;亇=亇.max(4*丮);}};let mut 丰=G::一(丬);while!丧.is_empty(){let 亀=(丰.且()&丁).不(丰);if 亀.is_empty(){for _ in 丧.iter(){倅(丰);}break;}for
v in(亀&丧).iter(){let 之=丁.不(G::一(v));let mut 严=丰;loop{let 丄=(严|严.且())&之;if 丄==严{break;}严=丄;}倅(严);}丧=丧.不(亀);丰|=亀;}(乶+亇)/4}fn 冱(丁:G,丬:F,丯:G)->C{if!丁.test(丬){return
0;}let 乙=丁.count();let mut 乶=0i64;let mut 亇=0i64;for v in(佁(丁)&丯).iter(){if v==丬{continue;}let 之=丁.不(G::一(v));let mut 严=G::一(丬);loop{let 丄=(严|严.且())&之;if
丄==严{break;}严=丄;}let 丮=C::from(乙-1-严.count());if 丮>0{乶+=4;亇=亇.max(4*丮);}}(乶+亇)/4}fn 冂(j:&I,q:F)->C{僟*(偶(j,1-q)-偶(j,q))}const 傊:C=4;const 傉:C=0;const 傋:C=0;#[derive(Clone,Copy,PartialEq)]struct
亷{all:G,仏:G,仺:G,}impl 亷{fn 仢(j:&I,举:F)->亷{{return 亷{all:G::P,仏:G::P,仺:G::P,};}}fn 丌(&self,丕:G)->C{10*C::from((self.all&丕).count())+10*C::from((self.仏&丕).count())+10*C::from((self.仺&丕).count())}}fn
倭(丁:G,丬:F,了:G,丅:亷)->C{if!丁.test(丬){return 0;}let 丧=(佁(丁)&了).不(G::一(丬));if 丧.is_empty(){return 0;}let 丈=俉(丁,丧|丅.all,丬.min(1),信);let 仉=俠.with(|乻|{let 乤=&乻.borrow()[丈];(乤.0==丁&&乤.1==丧&&乤.2==丅).then_some(乤.3)});if
let Some(下)=仉{return 下;}let 下=兗(丁,丬,丧,丅);俠.with(|乻|乻.borrow_mut()[丈]=(丁,丧,丅,下));下}const 信:F=1<<12;const 僇:(G,G,亷,C)=(G::P,G::P,亷{all:G::P,仏:G::P,仺:G::P,},-1,);thread_local!{static
俠:仓<J<(G,G,亷,C)>> =仓::new(vec![僇;信]);}fn 兗(丁:G,丬:F,mut 丧:G,丅:亷)->C{let 亘=|佱:G|{傊*C::from(佱.count())+4*傋*丅.丌(佱)/100};let mut 亇=0i64;let mut 丰=G::一(丬);while!丧.is_empty(){let
亀=(丰.且()&丁).不(丰);if 亀.is_empty(){for v in 丧.iter(){亇=亇.max(亘(丁.不(丰|G::一(v))));}break;}for v in(亀&丧).iter(){let 之=丁.不(G::一(v));let mut 严=丰;loop{let 丄=(严|严.且())&之;if
丄==严{break;}严=丄;}亇=亇.max(亘(之.不(严)));}丧=丧.不(亀);丰|=亀;}亇}fn 儕(j:&I,q:F,丣:G,专:G)->C{let 乷=|举:F|{if 举==j.丟(){100}else{傉}};let 丷=1-q;let 亟=if 乷(q)==0{0}else{倭(j.丁(丷),U[丷],专,亷::仢(j,丷),)};let
兏=if 乷(丷)==0{0}else{倭(j.丁(q),U[q],丣,亷::仢(j,q),)};(亟*乷(q)-兏*乷(丷))/400}const 傭:C=25;fn 兆(j:&I,q:F,丣:G,专:G)->C{let 伨=j.丟();let(丕,冪)=if 伨==q{(专,1-q)}else{(丣,q)};let
亳=j.丅(冪)&丕;let 七=(1..=3u8).rev().find(|&七|!(亳&j.仐(七)).is_empty());let 下=七.map_or(0,|七|傭*10*C::from(七)/100);if 伨==q{下}else{-下}}const 俼:C=0;const 僝:Z=12;fn
冤(丕:G,丵:G)->G{let(n,s)=(丵.但(),丵.佅());let(e,w)=(丵.俅(),丵.俆());丕&((n&(s|e|w))|(s&(e|w))|(e&w))}fn 儖(丁:G,丬:F,了:G)->G{if!丁.test(丬){return G::P;}let mut 万=G::P;for
v in(佁(丁)&了).不(G::一(丬)).iter(){let 之=丁.不(G::一(v));let mut 严=G::一(丬);loop{let 丄=(严|严.且())&之;if 丄==严{break;}严=丄;}万|=之.不(严);}万}fn 兹(j:&I,举:F,了:G)->G{let 丁=j.丁(举);let
係=冤(丁,j.丙(1-举));if 係.is_empty(){return 係;}係.不(儖(丁,U[举],了))}const 俻:C=0;fn 养(j:&I,q:F,丣:G,专:G)->C{if(俼==0&&俻==0)||j.乀()>僝{return 0;}let 伨=j.丟();let mut
乙=0;for(举,佀)in[(1-伨,俼),(伨,俻)]{if 佀==0{continue;}let 了=if 举==q{丣}else{专};let 下=佀*C::from(兹(j,举,了).count());乙+=if 举==q{下}else{-下};}乙}fn 値(j:&I,q:F)->C{if
j.三(q)+j.丢(q)>=0{return 0;}偳(j,j.丅(q)&j.丁(q))}const 傷:C=15;const 價:[C;2]=[3,1];const 僷:[C;2]=[4,20];fn 佶(j:&I,q:F)->[C;3]{侶(j,j.丅(q)&j.丁(q))}#[cfg(any(test,feature="analysis"))]fn
冾(j:&I,q:F)->C{俍(佶(j,q))}fn 俍([_,偲,仺]:[C;3])->C{let 個=|七:F|(3-價[七])*僷[七];-傷*偲+個(0)*偲+個(1)*仺}const 傥:C=0;const 储:C=3;const 傧:C=100;fn 偦(仟:C)->C{if 仟<0{return
0;}傥+储*仟.min(傧)/2}const 侑:K=2;const 俬:C=1;const 俫:C=3;const 傪:K=3;fn 今(j:&I,q:F)->C{let 丗=j.map().丗;let mut 丅=G::P;for 七 in 1..=傪.min(3){丅|=j.仐(七);}let
丅=丅&j.丅(q)&j.丁(q);if 丅.is_empty(){return 0;}let mut 仑=丗.不(j.丙(q));let mut 亩=G::P;let mut 丞=0;for 乗 in 1..=俫{仑=(仑|仑.且())&丗;let 亻=(丅&仑).不(亩);丞+=(乗-1)*C::from(亻.count());亩|=亻;if
亩==丅{return 俬*丞;}}丞+=俫*C::from(丅.不(亩).count());俬*丞}const 僬:C=1;const 僩:Z=7;const 僨:C=2;const 僪:O=false;const 僫:C=0;fn 使(j:&I,q:F)->C{冒(j,q,(僬,僩,僨,僪,僫),)}fn
冒(j:&I,q:F,(东,丒,仄,伍,偎):(C,Z,C,O,C),)->C{if 东==0||j.乀()<丒{return 0;}let 丗=j.map().丗;let mut 丅=j.丅(q)&j.丁(q)&j.仐(1);if 伍{let mut 丯=j.丅(1-q);for _ in 0..2{丯=(丯|丯.且())&丗;}丅=丅.不(丯);}if
丅==G::P{return 0;}let 偯=j.亅(q,1).不(j.丙(q));let 具=j.丙(q)|偯;let mut 仑=偯;let mut 亩=G::P;let mut 丞=0;let mut 偏=0;for 乗 in 1..仄{仑=(仑|仑.且())&具;let 亻=(丅&仑).不(亩);丞+=(乗-1)*C::from(亻.count());if
乗==1&&偎!=0&&q==j.丟(){偏=C::from((亻&j.亢()).count());}亩|=亻;if 亩==丅{break;}}丞+=(仄-1)*C::from(丅.不(亩).count());东*丞+偎*偏}fn 仇(j:&I,q:F)->C{{return 0;}}fn 倡(j:&I,q:F)->C{{return
0;}}fn 偤(j:&I,q:F,了:G)->C{{return 0;}}const 傯:C=4;const 傰:C=4;#[cfg(any(test,feature="analysis"))]fn 优(j:&I,q:F)->C{if j.乀()<伥{return 0;}偋(佶(j,q))}fn 偊(j:&I,乿:[C;3])->C{if
j.乀()<伥{return 0;}偋(乿)}fn 偋([兤,_,_]:[C;3])->C{傰*(兤-傯).max(0)}const 僺:C=8;fn 乡(j:&I,q:F)->(G,G){let 丁=j.丁(q);let 享=丁&j.丙(1-q).且();let 书=j.书()&丁;(享,享&(书|书.且()))}fn
偵(j:&I,q:F)->C{if(j.书()&j.丁(q)).is_empty(){return 0;}僺*C::from(乡(j,q).1 .count())}const 傛:C=4;const 傚:C=0;const 傜:Z=14;const 備:C=2;fn 任(j:&I,q:F)->C{{return
0;}}struct 俪{丗:G,乾:G,乪:G,}thread_local!{static 傝:仓<M<俪>> =const{仓::new(None)};}fn 儵(j:&I)->(G,G){傝.with(|一|{let mut 乧=一.borrow_mut();let 丗=j.map().丗;if
乧.as_ref().is_none_or(|z|z.丗!=丗){let 仸=仸(j);let mut 乾=G::P;for c in 丗.iter(){if 仸[c]<=備{乾.丨(c);}}*乧=Some(俪{丗,乾,乪:佳(j),});}乧.as_ref().map_or((G::P,G::P),|z|(z.乾,z.乪))})}fn
亗(j:&I,q:F)->C{if j.乀()>傜{return 0;}let(乾,乪)=儵(j);let mut 乙=0;let 丶=|乴:G|C::from(乴.count());let(乁,专)=(j.丁(q),j.丁(1-q));乙+=傛*(丶(乁&乾)-丶(专&乾));乙+=傚*(丶(乁&乪)-丶(专&乪));乙}fn
儰(j:&I,q:F)->C{{return 0;}}const 傲:C=20;const 傳:M<Z> =Some(45);const 傱:M<Z> =Some(30);fn 倱(j:&I,q:F)->C{let 仺=j.丅(q)&j.丁(q)&j.仐(3);C::from((仺&j.丁(1-q).且()).count())}fn
先(j:&I,q:F)->C{let 乃=j.map().丗.不(j.丙(0)|j.丙(1)).count();let 乐=|儲:M<Z>|儲.is_some_and(|儁|乃<=儁);let mut 仵=0;if 乐(傳){仵+=倱(j,q);}if 乐(傱){仵-=倱(j,1-q);}傲*仵}const
佖:F=17;const 僻:M<C> =Some(1000);const 倃:[C;佖]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const 俷:(Z,Z)=(5,15);const 俸:[C;佖]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const
僒:O={let mut i=0;let mut 倦=false;while i<佖{倦|=俸[i]!=倃[i];i+=1;}倦};fn 亓(侂:C,们:C)->C{if 们==100{侂}else{侂*们/100}}fn 儥(j:&I,q:F)->C{let(亼,hash)=儦(j,q);let 乤=(hash
as F)&(俧-1);let 仉=俦.with(|乻|{let 乻=乻.borrow();let(k,v)=&乻[乤];(*k==亼).then_some(*v)});if let Some(下)=仉{return 下;}let 丏=j.乀();let 争=if 僒&&(俷.0..=俷.1).contains(&丏){&俸}else{&倃};let
下=儧(j,q,争);俦.with(|乻|乻.borrow_mut()[乤]=(亼,下));下}const 俧:F=1<<12;const 佒:F=45;thread_local!{static 俦:仓<J<([Q;佒],C)>> =仓::new(vec![([Q::MAX;佒],0);俧]);}fn
儦(j:&I,q:F)->([Q;佒],Q){let mut k=[0u64;佒];let mut i=0;let mut 乣=|b:G|{k[i..i+3].copy_from_slice(&b.亿());i+=3;};for s in 0..2{乣(j.丙(s));乣(j.丁(s));乣(j.丅(s));}for
七 in 1..=3u8{乣(j.仐(七));}乣(j.丩());乣(j.书());乣(j.亢());乣(j.map().丗);乣(j.map().丫);k[39]=j.三(0)as Q;k[40]=j.三(1)as Q;k[41]=j.丢(0)as Q;k[42]=j.丢(1)as Q;k[43]=(q
as Q)|(j.丟()as Q)<<2|(j.丸()as Q)<<4|Q::from(j.乀())<<8;let 丝=match j.丝(){None=>0,Some(习::佑)=>1,Some(习::于(佊))=>2+佊 as Q,};k[44]=丝;let mut h:Q=0;for&i in&傢{h=h.wrapping_add(k[i].wrapping_mul((2*i
as Q+1).wrapping_mul(0x9e3779b97f4a7c15)),);}h=(h^(h>>31)).wrapping_mul(0x517cc1b727220a95);(k,h^(h>>29))}const 傢:[F;29]=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,27,28,29,30,31,32,39,40,41,42,43,];#[inline(always)]fn
儧(j:&I,q:F,w:&[C;佖])->C{let 乭=[侻(j,q,侑),侻(j,1-q,侑),];let 侪=俴==侑;let mut 佃=[G::P;2];let 乿=[佶(j,q),佶(j,1-q)];let 代=[俈(j,q,乿[0]),俈(j,1-q,乿[1]),];let(业,亡)=if
侪{倫(j,q,&代,||{let(丣,兦)=偁(j,q,乭[0]);let(专,冖)=偁(j,1-q,乭[1]);佃=[兦,冖];[丣,专]})}else{儩(j,q,乭)};let 偧=偦(亡[0])-偦(亡[1]);if j.丝().is_some(){return 业+偧;}let 业=match
僻{Some(佀)if 儑(j,j.丟())=>{let 业=if q==j.丟()&&业<=-仂/4{业+仂/2}else{业};if q==j.丟(){业+佀}else{业-佀}}_=>业,};let mut 业=业+亓(偧,w[6]);if w[..6].iter().any(|&x|x!=100){for(i,&们)in
w.iter().enumerate().take(5){let 佹=代[0][i]-代[1][i];业+=亓(佹,们)-佹;}let 偓=佺(亡[0])-佺(亡[1]);业+=亓(偓,w[5])-偓;}let(丣,专)=if 侪{(佃[1]&j.丁(q),佃[0]&j.丁(1-q),)}else{(了(j,q),了(j,1-q))};业-使(j,q)+使(j,1-q)-仇(j,q)+仇(j,1-q)-倡(j,q)+倡(j,1-q)-偊(j,乿[0])+偊(j,乿[1])-偬(j,q)+偬(j,1-q)+偤(j,q,丣)-偤(j,1-q,专)+亓(-2*値(j,q)+2*値(j,1-q),w[
7])+亓(冂(j,q),w[8])+亓(俍(乿[0])-俍(乿[1]),w[9],)+亓(-今(j,q)+今(j,1-q),w[10])+亓(冘(j,q,丣,专),w[11])+if 侪{亓(兇(j,q,&乭,&佃),w[11])}else{0}+亓(丩(j,q,丣)-丩(j,1-q,专),w[12],)+亓(偵(j,q)-偵(j,1-q),w[13])+亓(亗(j,q),w[14])+亓(任(j,q),w[15])+亓(儰(j,q),w[16])+先(j,q)+儕(j,q,丣,专)+兆(j,q,丣,专)+养(j,q,丣,专)}const
僁:Z=16;const 催:K=0;const 傒:K=0;const 傓:Z=20;const 僣:K=0;fn 倬(丏:Z)->O{(伥..=傓).contains(&丏)}fn 允(丏:Z)->O{(伥..=僁).contains(&丏)}fn 兺(j:&I)->G{let 丂=j.丟();(j.丁(丂)&j.仜()&j.map().丫).不(为(j,1-丂))}fn
儓(j:&I)->M<F>{let 丫=兺(j);if 丫.is_empty(){return None;}let 仱=健(j,1-j.丟());倠(丫,&仱).iter().next()}fn 冋(j:&I)->(I,J<L>){let mut 丱=j.clone();let mut 丩=J::new();{return(丱,丩);}}fn
元(j:&I)->(I,J<L>){let mut 丱=j.clone();let mut 丩=J::new();{return(丱,丩);}}fn 兿(j:&I)->(I,J<L>){{return(j.clone(),J::new());}}fn 作(j:&I,丆:&[L])->M<I>{let
mut 丄=j.clone();丆.iter().all(|&c|丄.乔(c)).then_some(丄)}fn 冞(j:&I,上:&[L])->J<L>{let 丂=j.丟();let mut 上=上.to_vec();for i in 0..上.len(){if!matches!(上[i],L::亚{..}){continue;}let
mut 偺=上.clone();偺.remove(i);let(Some(偹),Some(偻))=(作(j,&上),作(j,&偺))else{continue;};if 俒(&偻,丂)>俒(&偹,丂)||佣(&偻,1-丂,false,U[丂])<佣(&偹,1-丂,false,U[丂]){continue;}let
Some(乒)=作(j,&上[..i]).and_then(|串|儓(&串))else{continue;};let(x,y)=亙(乒);let mut 丿=上.clone();丿[i]=L::亶{x,y};if 作(j,&丿).is_some(){上=丿;}}上}struct 僯{冿:僶,丅:J<(Z,F,[K;傮])>,}const
位:F=1;const 僗:F=0;const 俤:M<F> =None;const 傍:乺=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亍{伂,佐,俩,}#[derive(Clone,Copy)]struct 佔{乷:Z,亏:F,令:F,仴:亍,乃:O,}const
僄:乺=1000.0;const 傘:传=50;const 傶:乺=4000.0;const 債:M<佔> =Some(佔{乷:100,亏:2,令:2,仴:亍::伂,乃:true,});const 僆:M<(C,F)> =Some((15,99));const 傿:F=8*位;const 僖:F=3*位;const
傸:F=56*位;const 僡:M<C> =None;const 傈:F=F::MAX;const 僛:(F,F)=(7,8);const 僘:Q=300*位 as Q;const 僕:F=2;const 傇:乺=0.75;const 傡:M<Z> =Some(6);const 傟:O=false;const
傞:C=10;const 傠:Z=6;#[derive(Clone,Copy)]struct 乚{九:M<也>,丹:M<也>,乖:M<也>,云:Q,}#[derive(Default)]struct 佗{丆:J<L>,伇:F,亪:Q,丠:F,两:F,倖:F,亹:F,业:M<C>,义:O,偪:O,伾:F,}#[derive(Clone)]struct
乽{丆:J<L>,伯:C,}struct 产{丆:J<L>,両:I,first:M<Q>,与:M<J<乽>>,}type 份=HashMap<Q,C,BuildHasherDefault<侎>>;struct 伀{丂:F,乊:O,丐:乚,亪:Q,伎:份,以:M<J<乂>>,佾:O,乘:M<伢>,伉:(F,F),亳:J<(F,C)>,}const
僧:C=0;const 僓:C=25;const 傂:O=true;const 傁:O=false;const 傀:M<K> =None;fn 亳(j:&I,丂:F)->J<(F,C)>{j.丅(1-丂).iter().filter_map(|一|{j.仩(一).map(|(_,七)|(一,10*C::from(七)))}).collect()}fn
兴(亳:&[(F,C)],両:&I,丂:F)->C{let(丣,专)=(両.丙(丂),両.丁(1-丂));亳.iter().filter(|&&(一,_)|丣.test(一)||!专.test(一)).map(|&(_,丌)|丌).sum()}fn 儈(j:&I,丠:&[乽],万:&mut Vec<乂>){let
令=丠.iter().map(|乏|乏.丆.as_slice());儉(j,令,(傂,傁,傀),万,);}fn 儉<'a>(j:&I,令:impl Iterator<Item=&'a[L]>,(书,且,七):(O,O,M<K>),万:&mut Vec<乂>,){let 丂=j.丟();let 乁=j.丁(丂);let
mut 伳=G::P;for 乏 in 令{for 丘 in 乏{if let L::井{x,y,..}|L::亦{x,y,..}=*丘{let 一=F::from(y)*Y+F::from(x);if 乁.test(一){伳|=G::一(一);}}}}if 伳.is_empty(){return;}let
乃=j.仜()&乁;let 三=j.三(丂);let 偔=|丘:L,万:&mut Vec<乂>|{if!万.iter().any(|a|a.丆()==[丘]){万.push(乂::仾(丘));}};if 书&&三>=亵&&j.丸().伩(){let mut 丕=伳;if 且{丕|=伳.且();}for
一 in(丕&乃).不(j.map().丫).iter(){let(x,y)=亙(一);偔(L::亚{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.丸().亮()){if 三>=10*C::from(七){for 一 in(伳&乃).iter(){let(x,y)=亙(一);偔(L::井{七,x,y},万);}}}}fn
依(j:&mut I,丆:&[L])->O{丆.iter().all(|&丘|j.乔(丘))}fn 亠(丆:&[L])->Q{let mut hash:Q=0xcbf29ce484222325;for 丘 in 丆{let(亐,a,b,c)=match*丘{L::亦{並,x,y}=>(1,Q::from(並),x,y),L::井{七,x,y}=>(2,Q::from(七),x,y),L::亶{x,y}=>(3,0,x,y),L::亚{x,y}=>(4,0,x,y),};let
亥=亐|a<<8|Q::from(b)<<40|Q::from(c)<<48;hash=(hash^亥).wrapping_mul(0x0100000001b3);}hash}fn 侙(両:&I,乏:&[L])->I{俏(&侚(両),乏)}fn 侚(両:&I)->I{let mut 丄=両.clone();丄.佥();丄}fn
俏(丏:&I,乏:&[L])->I{let mut 丄=丏.clone();for&丘 in 乏{丄.乔(丘);}丄.佥();丄}fn 仝(j:&I)->M<J<L>>{let 丂=j.丟();let 世=U[1-丂];let 伞=|丿:&I|丿.丝()==Some(习::于(丂));for 一 in
j.亢().iter(){if j.map().乗(一,世)!=1{continue;}let Some((並,_))=j.仩(一)else{continue;};let(x,y)=亙(世);let 丘=L::亦{並,x,y};let mut 丿=j.clone();if 丿.乔(丘)&&伞(&丿){return
Some(vec![丘]);}}let 乕=価(j,世,j.三(丂))?;let mut 丿=j.clone();(依(&mut 丿,&乕.丆)&&伞(&丿)).then_some(乕.丆)}fn 冑(j:&I,q:F,乱:C)->O{let 丌=倝(j,q,j.丅(q),U[1-q]);丌!=乳&&j.三(q)+乱*j.丢(q)>=丌}fn
偫(j:&I)->O{let 丂=j.丟();{return false;}}impl 伀{fn 倎(&self,両:&I)->O{self.佾&&両.丝()!=Some(习::于(self.丂))&&!冑(両,self.丂,僧)}fn 予(&self)->O{self.亪>=self.丐.云||self.丐.九.is_some_and(|t|也::now()>=t)}fn
业(&mut self,両:&I,丠:&[乽],仙:C)->C{self.亪+=1;self.佂(両,丠,仙)}fn 佂(&self,両:&I,丠:&[乽],仙:C)->C{let l=self;if 両.丝()==Some(习::于(l.丂)){return 仂;}let 仆=l.仆(両);if 丠.is_empty(){return
l.下(両).saturating_add(仆);}let 仙=仙.saturating_sub(仆);let mut 仭=C::MAX;let 丏=侚(両);for 乏 in 丠{仭=仭.min(l.下(&俏(&丏,&乏.丆)));if 仭<=仙{break;}}仭.saturating_add(仆)}fn
仆(&self,両:&I)->C{if self.亳.is_empty(){return 0;}兴(&self.亳,両,self.丂)*僓/100}fn 下(&self,j:&I)->C{let 伄=儥(j,self.丂);match&self.乘{Some(乘)if j.丝().is_none()=>伄+乘.侂(j,self.丂),_=>伄,}}fn
佽(&self,丬:&I,么:&I)->M<僯>{{None}}fn 倇(&self,乩:&mut Vec<乂>){if let Some(乘)=&self.乘{for 兪 in&乘.伾{乩.push(乂::仕(兪.clone()));}}}#[allow(clippy::too_many_arguments)]fn
兩(&mut self,么:&I,伈:C,乩:&[乂],乎:&[(C,F)],乫:&mut[O],丠:&[乽],伋:&mut 份,侳:O,)->(M<(F,I,C)>,O){let mut 丑=None;let mut 佝=伈;for&(併,丈)in 乎{if 乫[丈]{continue;}if 侳&&併!=C::MAX&&併<=佝-伈{return(丑,true);}if
self.予(){return(丑,false);}乫[丈]=true;let 丆=乩[丈].丆();let mut 丄=么.clone();if!依(&mut 丄,丆)||self.倎(&丄){伋.insert(亠(丆),C::MIN/4);continue;}let 业=self.业(&丄,丠,佝);伋.insert(亠(丆),业-伈);if
业>佝{佝=业;丑=Some((丈,丄,业));}}(丑,false)}fn 伭(&mut self,丬:&I,丠:&[乽],仃:&[Q],儏:O)->产{let l=self;let mut first=None;let mut 么=丬.clone();let mut 丆=J::new();let
mut 伈=l.业(&么,丠,C::MIN);let mut 伋=份::default();let mut 乩=J::new();let mut 乎=J::new();let mut 丞=0usize;while 么.丝().is_none()&&!l.予(){if 丆.is_empty()&&儏{match&l.以{Some(以)=>乩.clone_from(以),None=>{let
侸=if l.乊{(例,俲)}else{僛};侭(&么,&mut 乩,Some(侸));if let Some(乘)=l.乘.as_ref().filter(|g|g.兠){乩.push(乂::仕(乘.上.clone()));}l.倇(&mut 乩);l.以=Some(乩.clone());}}}else{if
丞<傈{儳(&么,&mut 乩);}else{侭(&么,&mut 乩,None);}l.倇(&mut 乩);}儈(&么,丠,&mut 乩);let 佽=l.佽(丬,&么);乎.clear();for(丈,亨)in 乩.iter().enumerate(){let k=亠(亨.丆());let 併=伋.get(&k).or(l.伎.get(&k)).copied();乎.push((併.unwrap_or(C::MAX),丈));}let
mut 俀=false;if!俀{乎.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乫=vec![false;乩.len()];if 丆.is_empty(){for(丈,亨)in 乩.iter().enumerate(){乫[丈]=仃.contains(&亠(亨.丆()));}}let
mut 丑=None;for 侳 in[true,false]{let(丳,内)=l.兩(&么,伈,&乩,&乎,&mut 乫,丠,&mut 伋,侳,);丑=丳;if 丑.is_some()||!内{break;}}let Some((丈,丄,业))=丑 else{break;};if 丆.is_empty(){first=Some(亠(乩[丈].丆()));}丆.extend_from_slice(乩[丈].丆());么=丄;伈=业;丞+=1;}for(k,亟)in
伋{let 倷=l.伎.entry(k).or_insert(亟);*倷=(*倷).max(亟);}产{丆,両:么,first,与:None,}}fn 令(&self,丄:&I)->J<J<L>>{let mut 万=J::new();if 丄.丝().is_some(){return 万;}let
乊=丄.丟();let 三=丄.三(乊);if let Some(乕)=価(丄,U[self.丂],三){万.push(乕.丆);}for 丮 in 倣(丄,例+僗,三,僖){万.push(丮.丆);}let mut 倲=J::new();儷(丄,&mut 倲);万.push(倲);let mut 专=伀{丂:乊,乊:true,丐:乚{云:僘,..self.丐},亪:0,伎:份::default(),以:None,佾:false,乘:None,伉:(0,0),亳:J::new(),};let
上=专.伭(丄,&[],&[],true);let mut 仃:J<Q> =上.first.into_iter().collect();万.push(上.丆);let mut 伇=1;while 伇<僕&&!仃.is_empty(){伇+=1;专.亪=0;let 上=专.伭(丄,&[],&仃,true);仃.extend(上.first);万.push(上.丆);}万.retain(|丆|!丆.is_empty());万}fn
倈(&self,両:&I)->J<乽>{let 丏=侚(両);let 伄={0};self.令(&丏).into_iter().map(|丆|{let 伯=self.下(&俏(&丏,&丆))-伄;乽{丆,伯}}).collect()}fn 亹(&mut self,丬:&I,亨:&乂,丠:&[乽])->M<产>{let
mut 丱=丬.clone();if!依(&mut 丱,亨.丆())||self.倎(&丱){return None;}self.亪+=1;let 之=self.伭(&丱,丠,&[],false);let mut 丆=亨.丆().to_vec();丆.extend_from_slice(&之.丆);Some(产{丆,両:之.両,first:Some(亠(亨.丆())),与:None,})}fn
伴(&self,上:&产,丠:&[乽])->C{let 业=self.佂(&上.両,丠,C::MIN);match&上.与{Some(与)if!与.is_empty()=>业.min(self.佂(&上.両,与,C::MIN)),_=>业,}}}impl 伀{fn 儝(&mut self,两:&[产],乑:&[M<C>],丠:&[乽],(乸,亊):(M<F>,F),丐:乚,义:&mut
亄,)->M<F>{let 乸=乸?;let 兽=|丈:F|乑[丈].unwrap_or(C::MIN);let mut 乎:J<F> =(0..两.len()).collect();乎.sort_by_key(|&丈|伡(兽(丈)));let mut 亏:J<F> =乎.into_iter().take(亊).collect();if!亏.contains(&乸){亏.push(乸);}let
mut 京:J<J<I>> =J::new();for&丈 in&亏{let 上=&两[丈];let mut 偨=J::new();if 上.両.丝().is_none(){let mut 丰:J<&[L]> =J::new();let 与=上.与.iter().flatten();for 乏 in
丠.iter().chain(与){if!丰.contains(&乏.丆.as_slice()){丰.push(&乏.丆);偨.push(侙(&上.両,&乏.丆));}}}京.push(偨);}let 乙:F=京.iter().map(J::len).sum();self.伉=(亏.len(),乙);let
mut 丧=乙;let mut 丑:M<(C,O,F)> =None;for(乯,&丈)in 亏.iter().enumerate(){let mut 乖=if 京[乯].is_empty(){self.伴(&两[丈],丠)}else{C::MAX};for 仴 in&京[乯]{let 下=self.兊(仴,丐,丧,义);丧-=1;乖=乖.min(下);}let
亠=(乖,丈==乸,伡(乯));let 侟=丑.is_none_or(|(d,t,r)|亠>(d,t,伡(r)));if 侟{丑=Some((乖,丈==乸,乯));}}丑.map(|(_,_,乯)|亏[乯])}fn 兊(&self,j:&I,丐:乚,丧:F,义:&mut 亄,)->C{if j.丝().is_some(){return
self.下(j);}let 乷=丧.max(1);let 伓=match 丐.乖{Some(乖)=>{let 乮=也::now();let 仹=乖.saturating_duration_since(乮).div_f64(乷 as 乺);乚{九:Some(乮+仹.mul_f64(0.6)),丹:Some(乮+仹),乖:None,云:Q::MAX,}}None=>乚{九:None,丹:None,乖:None,云:(丐.云/乷
as Q).max(1),},};let 个=俑(j,伓,义,None,(None,None));个.业.unwrap_or_else(||self.下(j))}}fn 兜(乑:&[M<C>],俄:&[O],(买,丈):(C,F),丯:C,mut 佲:impl FnMut(F)->C,)->M<F>{let
mut 伆=(佲(丈),丈);for(丛,业)in 乑.iter().enumerate(){let 你=业.is_some_and(|业|业>=买.saturating_sub(丯));if 丛==丈||!你||!俄[丛]{continue;}let 下=佲(丛);if 下>伆.0{伆=(下,丛);}}(伆.1!=丈).then_some(伆.1)}fn
兌(丐:乚,乷:Z)->乚{let 乮=也::now();let 佹=乺::from(乷)/100.0;let 丮=|t:也|乮+t.saturating_duration_since(乮).mul_f64(佹);乚{九:丐.九.map(丮),丹:丐.丹.map(丮),乖:None,云:(传::from(丐.云)*传::from(乷)/100).max(1)as
Q,}}impl 伀{fn 兝(&self,两:&[产],乑:&[M<C>],丠:&[乽],(买,丈):(C,F),(丯,仭):(C,F),)->M<F>{let l=self;let 佲=|上:&产|{if 上.両.丝()==Some(习::于(l.丂)){return 仂;}let 仆=l.仆(&上.両);let
与=上.与.as_deref().unwrap_or(&[]);let mut 仫:J<C> =丠.iter().chain(与).map(|乏|l.下(&侙(&上.両,&乏.丆))).collect();if 仫.is_empty(){return l.下(&上.両).saturating_add(仆);}仫.sort_unstable();仫.truncate(仭.max(1));let
伛:C=仫.iter().fold(0i64,|a,&v|a.saturating_add(v));(伛/仫.len()as C).saturating_add(仆)};let 俄:J<O> =两.iter().map(|上|上.与.is_some()).collect();兜(乑,&俄,(买,丈),丯,|i|佲(&两[i]))}fn
免(&self,两:&[产],乑:&[M<C>],丠:&[乽],(乸,乬):(M<F>,佔),(人,义):(乚,&mut 亄),)->M<F>{let 乸=乸?;let 仟=Duration::from_secs_f64(傶/1e6*侄().min(100.0),);let 人=乚{丹:人.丹.map(|丹|丹.checked_sub(仟).unwrap_or(丹)),..人};let
亐=if 乬.仴==亍::佐{亍::佐}else{亍::伂};let mut 乎:J<F> =(0..两.len()).filter(|&丈|丈!=乸&&乑[丈].is_some()).collect();乎.sort_by_key(|&丈|伡(乑[丈]));let 亏:J<F> =std::iter::once(乸).chain(乎).take(乬.亏.max(1)).collect();let
mut 京:J<J<I>> =J::new();for&丈 in&亏{let 上=&两[丈];let mut 亾:J<(C,I)> =J::new();if 上.両.丝().is_none(){let mut 丰:J<&[L]> =J::new();let 与=上.与.iter().flatten();for
乏 in 丠.iter().chain(与){if!丰.contains(&乏.丆.as_slice()){丰.push(&乏.丆);let 丱=侙(&上.両,&乏.丆);亾.push((self.下(&丱),丱));}}}亾.sort_by_key(|(伯,_)|*伯);亾.truncate(乬.令.max(1));京.push(亾.into_iter().map(|(_,丱)|丱).collect());}let
乙:F=京.iter().map(J::len).sum();let 冣=if 乬.乃{传::from(人.云)*傘/100}else{传::from(人.云)*传::from(100-乬.乷.min(100))/100};let 兔=Duration::from_secs_f64(僄/1e6*侄().min(100.0),);let
儣=(冣/乙.max(1)as 传).max(1)as Q;let mut 丧=乙;let mut 丑:M<(C,O,F)> =None;for(乯,&丈)in 亏.iter().enumerate(){let mut 乖=if 京[乯].is_empty(){self.伴(&两[丈],丠)}else{C::MAX};let
倯=|丧:F|match 人.丹{Some(丹)if 乬.乃=>{丹.saturating_duration_since(也::now()).div_f64(丧.max(1)as 乺)>=兔}_=>true,};let mut 亐=亐;let mut 倗=true;if 乬.乃&&亐==亍::伂&&!京[乯].is_empty()&&!倯(丧){if
乬.仴==亍::俩{亐=亍::佐;}else if 乯==0{return None;}else{丧-=京[乯].len();continue;}}for 仴 in&京[乯]{if 人.丹.is_some_and(|丹|也::now()>=丹){return 丑.map(|(_,_,乯)|亏[乯]);}if
亐==亍::伂&&!倯(丧){倗=false;丧-=1;continue;}let mut 伓=乚{九:None,丹:None,乖:None,云:儣,};if let Some(丹)=人.丹{let 乮=也::now();let 仹=丹.saturating_duration_since(乮).div_f64(丧.max(1)as
乺);let 九=if 亐==亍::伂{0.6}else{0.9};伓.九=Some(乮+仹.mul_f64(九));伓.丹=Some(乮+仹);伓.云=Q::MAX;}let 下=self.克(仴,亐,伓,义);丧-=1;乖=乖.min(下);}if!倗{if 乯==0{return None;}continue;}let
亠=(乖,丈==乸,伡(乯));let 侟=丑.is_none_or(|(d,t,r)|亠>(d,t,伡(r)));if 侟{丑=Some((乖,丈==乸,乯));}}丑.map(|(_,_,乯)|亏[乯])}fn 克(&self,j:&I,亐:亍,丐:乚,义:&mut 亄)->C{if j.丝().is_some(){return
self.下(j);}match 亐{亍::伂=>{let 个=俑(j,丐,义,None,(None,None));个.业.unwrap_or_else(||self.下(j))}亍::佐|亍::俩=>{if 仝(j).is_some(){return 仂;}let mut 主=伀{丂:self.丂,乊:false,丐,亪:0,伎:份::default(),以:None,佾:偫(j),乘:None,伉:(0,0),亳:J::new(),};let
上=主.伭(j,&[],&[],true);主.佂(&上.両,&[],C::MIN)}}}}fn 倽(两:&[产],両:&I)->M<J<乽>>{两.iter().find(|p|p.与.is_some()&&p.両.兼(両)).and_then(|p|p.与.clone())}fn 关(丳:&[乽],丠:&mut
Vec<乽>)->O{let 久:J<_> =丠.iter().map(|r|r.丆.clone()).collect();for 乏 in 丳{if 丠.iter().any(|r|r.丆==乏.丆){continue;}丠.push(乏.clone());}丠.sort_by_key(|乏|乏.伯);丠.truncate(傿);丠.iter().map(|r|&r.丆).ne(&久)}fn
俐(j:&I,丐:乚,义:&mut 亄)->佗{偰(j,丐,义,None)}fn 偰(j:&I,丐:乚,义:&mut 亄,乘:M<伢>,)->佗{let 偸=允(j.乀());let 予=(傒!=0&&倬(j.乀())&&仝(j).is_none()).then(||冋(j)).filter(|(_,丩)|!丩.is_empty());let
乓=予.as_ref().map_or(j,|(丱,_)|丱);let 偟=(僣!=0&&倬(j.乀())&&仝(乓).is_none()).then(||兿(乓)).filter(|(_,丅)|!丅.is_empty());let 乓=偟.as_ref().map_or(乓,|(丱,_)|丱);let
倻=(偸&&催!=0&&仝(乓).is_none()).then(||元(乓)).filter(|(_,丩)|!丩.is_empty());let 伄=倻.as_ref().map_or(乓,|(丱,_)|丱);let mut 个=俑(伄,丐,义,乘,(俤,債));if let Some((_,丩))=倻{个.丆.splice(0..0,丩);}if
let Some((_,丅))=偟{个.丆.splice(0..0,丅);}if let Some((_,丩))=予{个.丆.splice(0..0,丩);}if 偸&&false{个.丆=冞(j,&个.丆);}个}fn 俑(j:&I,丐:乚,义:&mut 亄,乘:M<伢>,(乖,乬):(M<F>,M<佔>),)->佗{let
丂=j.丟();let mut 个=佗::default();if j.丝().is_some(){return 个;}if let Some(丆)=仝(j){个.丆=丆;个.业=Some(仂);return 个;}let 串=|乷:乺|match(丐.九,丐.丹){(Some(九),Some(丹))=>Some(九+(丹-九).mul_f64(乷)),_=>None,};if
傡.is_some_and(|丏|j.乀()>=丏){义.両();}if 义.六(j){let 丆=义.丏(j,串(0.4));let 儌=丆.iter().any(|丘|{matches!(丘,L::井{..}|L::亶{..}|L::亚{..})});let 今=傟&&!儌&&j.乀()>=傠&&j.三(丂)>=傞;if!今{个.义=true;个.丆=丆;return
个;}义.両();}let 人=丐;let 丐=乬.filter(|乬|!乬.乃).map_or(丐,|乬|兌(丐,乬.乷));let 串=|乷:乺|match(丐.九,丐.丹){(Some(九),Some(丹))=>Some(九+(丹-九).mul_f64(乷)),_=>None,};let mut
主=伀{丂,乊:false,丐:乚{九:串(傇),..丐},亪:0,伎:份::default(),以:None,佾:偫(j),乘,伉:(0,0),亳:{亳(j,丂)},};let mut 丠=J::new();let mut 两:J<产> =J::new();let mut 仃=J::new();let
mut 佧=false;let mut 亹:J<乂> =J::new();let mut 兂:M<C> =None;let mut 乓=主.乘.as_ref().filter(|g|g.乓).map(|g|乂::仕(g.上.clone()));while 个.伇<傸&&(两.is_empty()||!主.予()){let
俋=match 乓.take(){Some(亨)=>主.亹(j,&亨,&丠),None=>None,};let 上=if let Some(上)=俋{上}else if 佧{let Some(亨)=亹.pop()else{break;};match 主.亹(j,&亨,&丠){Some(上)=>上,None=>continue,}}else{主.伭(j,&丠,&仃,true)};个.伇+=1;let
促=两.iter().any(|p|p.丆==上.丆);let first=上.first;let 俌=主.予();let mut 上=上;let mut 偆=false;let 冭=match(僡,兂){(Some(仟),Some(买))=>{let 仙=买.saturating_sub(仟);!俌&&!促&&主.佂(&上.両,&丠,仙)<=仙}_=>false,};if!俌&&!促&&!冭{let
丳=倽(&两,&上.両).unwrap_or_else(||主.倈(&上.両));偆=关(&丳,&mut 丠);上.与=Some(丳);}if!促{两.push(上);}if 俌{break;}if!偆&&!佧{match first{Some(first)=>仃.push(first),None=>{佧=true;亹=主.以.clone().unwrap_or_default();亹.retain(|a|!仃.contains(&亠(a.丆())));let
佽=主.佽(j,j);let 亟=|a:&乂|{主.伎.get(&亠(a.丆())).copied().unwrap_or(C::MIN)};let mut 俀=false;if!俀{亹.sort_by_key(亟);}}}}}let 儤=!主.予();个.亹=F::from(佧);个.亪=主.亪;个.丠=丠.len();个.两=两.len();let
侲=||丐.丹.is_some_and(|t|也::now()>=t);let mut 乑:J<M<C>> =vec![None;两.len()];for 丈 in(0..两.len()).rev(){if 丈+1<两.len()&&侲(){break;}乑[丈]=Some(主.伴(&两[丈],&丠));}let
件=|乑:&[M<C>]|{let mut 丑:M<(C,F)> =None;for(丈,业)in 乑.iter().enumerate().rev(){if let Some(业)=*业{if 丑.is_none_or(|(买,_)|业>买){丑=Some((业,丈));}}}丑};let mut
丑=件(&乑);主.丐.九=丐.丹;while let Some((_,丈))=丑{if 两[丈].与.is_some()||侲(){break;}let 丳=倽(&两,&两[丈].両).unwrap_or_else(||主.倈(&两[丈].両));两[丈].与=Some(丳);个.倖+=1;乑[丈]=Some(主.伴(&两[丈],&丠));丑=件(&乑);}if
let(Some((丯,仭)),Some((买,丈)))=(僆,丑){if!侲(){if let Some(丛)=主.兝(&两,&乑,&丠,(买,丈),(丯,仭)){丑=Some((乑[丛].unwrap_or(C::MIN),丛));}}}if let Some(乬)=乬.filter(|乬|!乬.乃||儤){let
乸=丑.map(|(_,丈)|丈);let 伆=主.免(&两,&乑,&丠,(乸,乬),(人,义));if let Some(丈)=伆{丑=Some((乑[丈].unwrap_or(C::MIN),丈));}}else if let Some(亊)=乖{let 俋=也::now();for(丈,业)in
乑.iter_mut().enumerate(){业.get_or_insert_with(||主.伴(&两[丈],&丠));}丑=件(&乑);let 乸=丑.map(|(_,丈)|丈);let 侥=主.儝(&两,&乑,&丠,(乸,亊),丐,义);if let Some(丈)=侥{丑=Some((乑[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乀(),主.伉.0,主.伉.1,K::from(侥.is_some()&&侥!=乸),俋.elapsed
().as_secs_f64()*1000.0);}个.业=丑.map(|(业,_)|业);if let Some((_,丈))=丑{个.偪=主.乘.as_ref().is_some_and(|g|!g.上.is_empty()&&两[丈].丆.starts_with(&g.上));个.伾=主.乘.as_ref().map_or(0,|g|{g.伾.iter().filter(|p|p.iter().all(|c|两[丈].丆.contains(c))).count()});let
mut 乜=j.clone();for&丘 in&两[丈].丆{if 乜.乔(丘){个.丆.push(丘);}}}个}fn 公(丐:&dyn Fn(也,Z)->乚,mut 义:亄,侱:impl BufRead,佸:impl Write,)->Result<(),乨>{let mut 典=俵::default();乱(侱,佸,|伐,交,丏,乓|match
I::read(伐,交,些::侉,丏){Ok(j)=>{let 亀=乘(&j,&mut 典);let 个=match 亀{Some(乘)=>{偰(&j,丐(乓,丏),&mut 义,Some(乘))}None=>俐(&j,丐(乓,丏),&mut 义),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丏,个.伇,个.亪,个.丠,个.倖,个.亹,K::from(个.偪),个.伾,乓.elapsed());僾(&个.丆)}Err(仳)=>{eprintln!("plan: cannot read the input: {}"
,仳);"WAIT".to_string()}},)}#[derive(Default)]struct 俵{冽:BTreeMap<Z,F>,}struct 伢{上:J<L>,兠:O,乓:O,伾:J<J<L>>,兟:J<(F,C,C)>,偕:C,}impl 伢{fn 侂(&self,j:&I,q:F)->C{if
self.偕==0{return 0;}let(乁,专)=(j.丁(q),j.丁(1-q));let mut 乙=0;for&(一,下,伺)in&self.兟{乙+=if 乁.test(一){下}else if 专.test(一){-下}else{伺};}self.偕*乙/4}}fn 乘(j:&I,丠:&mut
俵)->M<伢>{let 乮=j.乀();{return None;}}const 傮:F=8;enum 傅{冺,}struct 僶{q:F,d:[K;T],乶:G,伍:G,乾:傅,冼:O,三:C,}const 傃:乺=45.0;const 傗:乺=800.0;const 俿:乺=1.0;const
僢:乺=0.7;fn 丐(乓:也,丏:Z)->乚{if let Some(云)=冸("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乚{九:None,丹:None,乖:None,云,};}let
俐=if 丏==1{俿.min(10.0)}else{俿};let 会=(侄()*俐).min(100.0);let 党=if 丏==1{傗}else{傃};let 中=Duration::from_secs_f64(党/1000.0*会);let 乖=俤.map(|_|{let 会=侄().min(100.0);乓+Duration::from_secs_f64(傍/1000.0*会)});乚{九:Some(乓+中.mul_f64(僢)),丹:Some(乓+中),乖,云:Q::MAX,}}const
僎:F=8;const 僈:他=他{丕:2,丢:0,三:1,丮:1,乶:2,佉:2,为:4,任:1,乪:0,侞:false,乎:像,};const 僔:Z=0;const 像:五=五::侍{仄:6};const 働:K=K::MAX;const 僊:C=1;const 僲:仯=仯::俞;const 僋:C=16;const
僉:C=0;const 僌:F=32;fn 义()->亄{入(僌)}fn 入(亊:F)->亄{let 亲=仗::企{乱:僎,亊,乄:僈,佻:僔,};let 丼=僞.iter().map(|&乢|临{佼:働,仇:僊,佪:僋,佚:僉,..乢}).collect();亄::丽(亲,丼,临::佘).冶(僲)}fn
main(){let 再=io::stdin();let 冎=io::stdout();if let Err(仳)=公(&丐,义(),再.lock(),冎.lock()){eprintln!("plan: {}",仳);std::process::exit(1);}}const 僳:&str="CG_TIME_SCALE";fn
侄()->乺{全(冸(僳).ok().as_deref())}fn 全(下:M<&str>)->乺{下.and_then(|交|交.trim().parse::<乺>().ok()).filter(|会|会.is_finite()&&*会>0.0).unwrap_or(1.0)}const _:()=assert!(傖==16);const
傖:F=16;const 傆:乺=0.4;const 僀:K=4;#[derive(Clone,Copy)]struct 伧{乪:G,倕:G,伷:G,}impl 伧{fn 仢(j:&I)->伧{let(a,伮)=偐(j,U[0]);let(b,佤)=偐(j,U[1]);let 乙=a[U[1]];let
侴=伮[U[1]];let mut 乧=伧{乪:G::P,倕:G::P,伷:G::P,};for 一 in j.map().丗.iter(){if 伮[一]==K::MAX||佤[一]==K::MAX{continue;}if 伮[一].abs_diff(佤[一])<=1{乧.倕.丨(一);}if 伮[一].abs_diff(佤[一])<=僀{乧.伷.丨(一);}let
兡=佌::from(伮[一])+佌::from(佤[一])==佌::from(侴);if 乙>0.0&&兡&&一!=U[0]&&一!=U[1]&&a[一]*b[一]/乙>=傆{乧.乪.丨(一);}}乧}fn 佳(&self)->G{self.乪&self.伷}}fn 冐(j:&I,冉:G)->[K;T]{let
丗=j.map().丗;let mut 万=[K::MAX;T];let mut 亣=冉&丗;let mut 亀=亣;let mut 东=0u8;while!亀.is_empty(){for 一 in 亀.iter(){万[一]=东;}let 丄=(亀.且()&丗).不(亣);亣|=丄;亀=丄;东=东.saturating_add(1);}万}fn
偐(j:&I,丒:F)->([乺;T],[K;T]){let 乛=冐(j,G::一(丒));let mut 乎:J<F> =j.map().丗.iter().filter(|&c|乛[c]!=K::MAX).collect();乎.sort_by_key(|&c|乛[c]);let mut 丶=[0.0;T];丶[丒]=1.0;for
一 in 乎{if 一==丒{continue;}let 丵=G::一(一).且()&j.map().丗;丶[一]=丵.iter().filter(|&n|乛[n]!=K::MAX&&乛[n]+1==乛[一]).map(|n|丶[n]).sum();}(丶,乛)}const Y:F=12;const
T:F=Y*Y;const 二:F=4*Y;const 亸:Q=(1<<二)-1;const 低:Q=1|1<<12|1<<24|1<<36;const 侊:Q=低<<11;const 俺:Q=(1<<Y)-1;static 偾:[[Q;3];T]=儀();const fn 儀()->[[Q;3];T]{let
mut 偭=[[0u64;3];T];let mut 一=0;while 一<T{let(x,y)=(一%Y,一/Y);let mut 丄=[F::MAX;4];if y>0{丄[0]=一-Y;}if y+1<Y{丄[1]=一+Y;}if x>0{丄[2]=一-1;}if x+1<Y{丄[3]=一+1;}let
mut i=0;while i<4{if 丄[i]!=F::MAX{偭[一][丄[i]/二]|=1<<(丄[i]%二);}i+=1;}一+=1;}偭}#[derive(Clone,Copy,Debug,PartialEq)]struct G([Q;3]);impl G{const P:G=G([0;3]);const
偽:G=G([亸;3]);#[inline]fn 一(一:F)->G{let mut 乴=G::P;乴.丨(一);乴}#[inline]fn 丵(一:F)->G{G(偾[一])}#[inline]fn test(self,一:F)->O{(self.0[一/二]>>(一%二))&1!=0}#[inline]fn
丨(&mut self,一:F){self.0[一/二]|=1<<(一%二);}#[inline]fn clear(&mut self,一:F){self.0[一/二]&=!(1<<(一%二));}#[inline]fn is_empty(self)->O{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
亿(self)->[Q;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 不(self,丛:G)->G{G([self.0[0]&!丛.0[0],self.0[1]&!丛.0[1],self.0[2]&!丛.0[2],])}#[inline]fn
iter(self)->侈{侈{侷:self.0,串:0,}}#[inline]fn 但(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俺)<<(二-Y)),(b>>Y)|((c&俺)<<(二-Y)),c>>Y,])}#[inline]fn 佅(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亸,((b<<Y)&亸)|(a>>(二-Y)),((c<<Y)&亸)|(b>>(二-Y)),])}#[inline]fn
俅(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侊&亸,(b>>1)&!侊&亸,(c>>1)&!侊&亸,])}#[inline]fn 俆(self)->G{let[a,b,c]=self.0;G([(a<<1)&!低&亸,(b<<1)&!低&亸,(c<<1)&!低&亸,])}#[inline]fn
且(self)->G{let l=self;l.但()|l.佅()|l.俅()|l.俆()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丛:G)->G{G([self.0[0]&丛.0[0],self.0[1]&丛.0[1],self.0[2]&丛.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丛:G)->G{G([self.0[0]|丛.0[0],self.0[1]|丛.0[1],self.0[2]|丛.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丛:G){*self=*self|丛;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::偽.不(self)}}struct 侈{侷:[Q;3],串:F,}impl Iterator for 侈{type Item=F;#[inline]fn
next(&mut self)->M<F>{let l=self;while l.串<3{let 佰=l.侷[l.串];if 佰!=0{l.侷[l.串]=佰&(佰-1);return Some(l.串*二+佰.trailing_zeros()as F);}l.串+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{亦{並:Z,x:K,y:K},井{七:K,x:K,y:K},亶{x:K,y:K},亚{x:K,y:K},}impl L{fn 农(&self)->乨{match*self{L::亦{並,x,y}=>format!("MOVE {} {x} {y}",並),L::井{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亶{x,y}=>format!("BUILD MINE {x} {y}"),L::亚{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
僾(丆:&[L])->乨{if 丆.is_empty(){return "WAIT".to_string();}let mut 乇=乨::with_capacity(16*丆.len());for(丈,丘)in 丆.iter().enumerate(){if 丈>0{乇.push(';');}乇.push_str(&丘.农());}乇}#[derive(Clone,Copy,PartialEq,Default)]enum
些{余,冻,僼,#[default]侉,}impl 些{fn 亮(self)->K{match self{些::余=>1,_=>3,}}fn 佛(self)->O{matches!(self,些::僼|些::侉)}fn 伩(self)->O{self==些::侉}}const 亜:K=K::MAX;struct
仁{乹:G,丗:G,丫:G,乗:Box<[K]>,且:[[[K;4];T];2],}thread_local!{static 傴:RefCell<M<Arc<仁>>> =const{RefCell::new(None)};}impl 仁{fn 冄(乹:G,丫:G)->Arc<仁>{傴.with(|介|{let
mut 介=介.borrow_mut();if let Some(伔)=介.as_ref(){if 伔.乹==乹&&伔.丫==丫{return Arc::clone(伔);}}let 伔=Arc::new(仁::佞(乹,丫));*介=Some(Arc::clone(&伔));伔})}fn 佞(乹:G,丫:G)->仁{let
丗=!乹;const 僤:[[(什,什);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 且=[[[亜;4];T];2];for(q,丞)in 僤.iter().enumerate(){for 一 in
丗.iter(){let(x,y)=((一%Y)as 什,(一/Y)as 什);let mut 丶=0;for&(侦,侧)in 丞{let(伻,似)=(x+侦,y+侧);if(0..Y as 什).contains(&伻)&&(0..Y as 什).contains(&似){let 丄=似 as F*Y+伻
as F;if 丗.test(丄){且[q][一][丶]=丄 as K;丶+=1;}}}}}let mut 乗=vec![亜;T*T].into_boxed_slice();let mut 便=[0u8;T];for 丒 in 丗.iter(){let 仦=&mut 乗[丒*T..(丒+1)*T];仦[丒]=0;便[0]=丒
as K;let(mut 侮,mut 俎)=(0,1);while 侮<俎{let 一=便[侮]as F;侮+=1;for&丄 in&且[0][一]{if 丄!=亜&&仦[丄 as F]==亜{仦[丄 as F]=仦[一]+1;便[俎]=丄;俎+=1;}}}}仁{乹,丗,丫,乗,且,}}#[inline]fn
乗(&self,丒:F,乞:F)->K{self.乗[丒*T+乞]}}const 傾:Z=100;const 亵:C=15;const 僸:[C;3]=[1,4,20];const U:[F;2]=[0,T-1];#[derive(Clone,Copy,PartialEq)]enum 习{于(F),佑,}enum
事{侔,侓(F),何(F),}#[derive(Clone)]struct I{map:Arc<仁>,丸:些,与:[G;2],丁:[G;2],乁:G,乥:G,丅:[G;2],七:[G;3],亯:G,仪:[Z;T],三:[C;2],丢:[C;2],丟:F,乀:Z,仡:Z,丝:M<习>,仠:O,伶:[O;2],}impl
I{fn 兼(&self,丛:&I)->O{let l=self;Arc::ptr_eq(&l.map,&丛.map)&&l.丸==丛.丸&&l.与==丛.与&&l.丁==丛.丁&&l.乁==丛.乁&&l.乥==丛.乥&&l.丅==丛.丅&&l.七==丛.七&&l.亯==丛.亯&&l.仪==丛.仪&&l.三==丛.三&&l.丢==丛.丢&&l.丟==丛.丟&&l.乀==丛.乀&&l.仡==丛.仡&&l.丝==丛.丝}}fn
儸(mut 严:G,与:G)->G{loop{let 丄=(严|严.且())&与;if 丄==严{return 严;}严=丄;}}fn 充(光:G,一:F)->O{const 僚:[(什,什);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
从=Y as 什;let(x,y)=((一%Y)as 什,(一/Y)as 什);let mut 伵=[false;8];for(侽,&(侦,侧))in 伵.iter_mut().zip(僚.iter()){let(伻,似)=(x+侦,y+侧);*侽=(0..从).contains(&伻)&&(0..从).contains(&似)&&光.test((似*从+伻)as
F);}let Some(乓)=伵.iter().position(|&侽|!侽)else{return true;};let mut 偛=0;let mut 举=false;let mut 佬=false;for 东 in 1..=8{let 串=(乓+东)%8;if 伵[串]{if!佬{佬=true;举=false;}举|=串%2==0;}else
if 佬{佬=false;偛+=F::from(举);}}偛<=1}fn 倳(严:G,与:G,一:F)->G{let 丵=G::丵(一);if!(丵&严).is_empty()&&(丵&与).不(严).is_empty(){严|G::一(一)}else{儸(严,与)}}fn 亞(与:G,伏:F)->G{if!与.test(伏){return
G::P;}let mut 严=G::一(伏);loop{let 丄=(严|严.且())&与;if 丄==严{return 严;}严=丄;}}impl I{fn 丟(&self)->F{self.丟}fn 乀(&self)->Z{self.乀}fn 丝(&self)->M<习>{self.丝}fn 丸(&self)->些{self.丸}fn
伕(&self,q:F)->C{let l=self;let 丅=l.丅[q];l.三[q]+10*C::from((丅&l.七[0]).count())+20*C::from((丅&l.七[1]).count())+30*C::from((丅&l.七[2]).count())}fn 三(&self,q:F)->C{self.三[q]}fn
丢(&self,q:F)->C{self.丢[q]}fn 俘(&self,q:F)->F{self.丅[q].count()as F}fn map(&self)->&仁{&self.map}fn 丙(&self,q:F)->G{self.与[q]}fn 丁(&self,q:F)->G{self.丁[q]}fn
丅(&self,q:F)->G{self.丅[q]}fn 仩(&self,一:F)->M<(Z,K)>{let l=self;(l.丅[0]|l.丅[1]).test(一).then(||(l.仪[一],l.侵(一)))}fn 亢(&self)->G{self.丅[self.丟]&self.亯}fn
丩(&self)->G{self.乁}fn 书(&self)->G{self.乥}fn 冦(&self,一:F)->M<K>{(一<T&&(self.丅[0]|self.丅[1]).test(一)).then(||self.侵(一))}fn 仐(&self,七:K)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
册(&mut self,q:F){let l=self;let 冬=l.仠;if l.仠{debug_assert_eq!(l.丁,[亞(l.与[0],U[0]),亞(l.与[1],U[1])]);}else{l.丁=[亞(l.与[0],U[0]),亞(l.与[1],U[1])];l.仠=true;}let
儚=l.丅[q].不(l.丁[q]);l.俁(儚);if!(冬&&l.伶==[true;2]){l.候();}debug_assert_eq!(l.丢,[l.佭(0),l.佭(1)]);l.三[q]+=l.丢[q];if l.三[q]<0{l.三[q]=0;l.俁(l.丅[q]);l.伶[q]=false;}l.亯|=l.丅[q];}fn
候(&mut self){for q in 0..2{self.倘(q);}}fn 倘(&mut self,q:F){self.丢[q]=self.佭(q);self.伶[q]=true;}fn 佭(&self,q:F)->C{let l=self;let 丁=l.丁[q];let 丅=丁&l.丅[q];let
mut 丢=C::from(丁.count())+4*C::from((丁&l.乁).count());for(七,冨)in 僸.iter().enumerate(){丢-=冨*C::from((丅&l.七[七]).count());}丢}fn 佥(&mut self){let l=self;if l.丝.is_some(){return;}if
l.丟==1{if l.乀>=傾{l.丝=Some(match l.伕(0).cmp(&l.伕(1)){俚=>习::于(0),俛=>习::于(1),俙=>习::佑,});return;}l.乀+=1;}l.丟=1-l.丟;l.册(l.丟);}fn 侾(&mut self,丆:&[L]){let l=self;if
l.丝.is_some(){return;}let 侩=l.仡;for&丘 in 丆{if l.儠(丘,侩){continue;}l.乔(丘);if l.丝.is_some(){return;}}l.佥();}fn 儠(&self,丘:L,侩:Z)->O{let l=self;match 丘{L::亦{並,x,y}=>{l.伅(x,y).is_none()||並>=侩||l.倮(l.丟,並).is_none()}L::井{七,x,y}=>{l.伅(x,y).is_none()||七==0||七>l.丸.亮()}L::亶{x,y}|L::亚{x,y}=>{l.伅(x,y).is_none()}}
}#[inline]fn 伅(&self,x:K,y:K)->M<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乹.test(y*Y+x)).then_some(y*Y+x)}fn 倮(&self,q:F,並:Z)->M<F>{self.丅[q].iter().find(|&一|self.仪[一]==並)}#[inline]fn
侵(&self,一:F)->K{if self.七[0].test(一){1}else if self.七[1].test(一){2}else{3}}fn 伪(&self,乊:F)->G{let 书=self.乥&self.与[乊];let 丁=self.丁[乊];书|(丁&(丁&书).且())}fn
亅(&self,q:F,七:K)->G{let l=self;debug_assert!((1..=3).contains(&七));let 乊=1-q;let 丅=l.丅[0]|l.丅[1];let 伲=l.仜();let 冥=match 七{1 if l.丸==些::余=>l.七[1]|l.七[2],1=>丅,2=>l.七[1]|l.七[2],_=>G::P,};let
亅=伲|l.与[乊].不(冥);if 七<3{亅.不(l.伪(乊))}else{亅}}fn 佦(&self,q:F)->[G;3]{let l=self;let 乊=1-q;let 丅=l.丅[0]|l.丅[1];let 伲=l.仜();let 专=l.与[乊];let 仏=l.七[1]|l.七[2];let
冮=if l.丸==些::余{仏}else{丅};let 伪=l.伪(乊);let 仰=[(伲|专.不(冮)).不(伪),(伲|专.不(仏)).不(伪),伲|专,];debug_assert!((1..=3u8).all(|七|仰[F::from(七)-1]==l.亅(q,七)));仰}fn 佟(&self,q:F,七:K,一:F)->O{let
l=self;let 乊=1-q;let 倶=l.丅[0].test(一)||l.丅[1].test(一);let 倓=if l.与[乊].test(一){let 仏=l.七[1].test(一)||l.七[2].test(一);let 儆=match 七{1 if l.丸==些::余=>!仏,1=>!倶,2=>!仏,_=>true,};儆&&(七>=3||!l.儊(乊,一))}else{l.map.丗.test(一)&&!倶&&!l.乁.test(一)&&!l.乥.test(一)&&一!=U[0]&&一!=U[1]};debug_assert_eq!(倓,l.亅(q,七).test(一));
倓}fn 儊(&self,乊:F,一:F)->O{let l=self;let 伍=|串:F|l.乥.test(串)&&l.丁[乊].test(串);l.乥.test(一)||(l.丁[乊].test(一)&&l.map.且[0][一].iter().take_while(|&&丄|丄!=亜).any(|&丄|伍(F::from(丄))))}fn
假(&self,q:F,一:F)->O{let 丁=self.丁[q];丁.test(一)||!(G::丵(一)&丁).is_empty()}fn 伹(&self,q:F)->G{self.丁[q]|self.丁[q].且()}fn 仜(&self)->G{let l=self;let 丅=l.丅[0]|l.丅[1];let
儽=G::一(U[0])|G::一(U[1]);l.map.丗.不(丅|l.乁|l.乥|儽)}fn 乔(&mut self,丘:L)->O{let l=self;if l.丝.is_some(){return false;}let q=l.丟;let 仛=match 丘{L::井{七,x,y}=>l.冟(q,七,x,y),L::亦{並,x,y}=>l.兘(q,並,x,y),L::亶{x,y}=>l.佞(q,true,x,y),L::亚{x,y}=>l.佞(q,false,x,y),};let
Some(仛)=仛 else{return false;};match 仛{事::侔=>{}事::侓(一)if l.仠=>{l.丁[q]=倳(l.丁[q],l.与[q],一);}事::何(一)if l.仠=>{l.丁[q]=倳(l.丁[q],l.与[q],一);let 专=l.丁[1-q];l.丁[1-q]=if!专.test(一){专}else
if 一!=U[1-q]&&充(专,一){专.不(G::一(一))}else{亞(l.与[1-q],U[1-q])};}事::侓(_)=>l.丁[q]=亞(l.与[q],U[q]),事::何(_)=>{l.丁=[亞(l.与[0],U[0]),亞(l.与[1],U[1])];}}debug_assert!(!l.仠||l.丁==[亞(l.与[0],U[0]),亞(l.与[1],U[1])]);if
matches!(仛,事::何(_)){l.候();}else{l.倘(q);}if!l.与[0].test(U[0]){l.丝=Some(习::于(1));}else if!l.与[1].test(U[1]){l.丝=Some(习::于(0));}true}fn 俁(&mut self,丕:G){let
l=self;l.丅[0]=l.丅[0].不(丕);l.丅[1]=l.丅[1].不(丕);for 七 in&mut l.七{*七=七.不(丕);}l.亯=l.亯.不(丕);}fn 偮(&mut self,q:F,一:F)->事{let l=self;if(l.丅[0]|l.丅[1]).test(一){l.俁(G::一(一));}debug_assert!(!l.亯.test(一));l.乁.clear(一);l.乥.clear(一);let
乊=1-q;if l.与[乊].test(一){l.与[乊].clear(一);l.与[q].丨(一);事::何(一)}else if l.与[q].test(一){事::侔}else{l.与[q].丨(一);事::侓(一)}}fn 冟(&mut self,q:F,七:K,x:K,y:K)->M<事>{let
l=self;if 七==0||七>l.丸.亮(){return None;}let 一=l.伅(x,y)?;let 丌=10*C::from(七);if l.三[q]<丌||!l.假(q,一)||!l.佟(q,七,一){return None;}let 仛=l.偮(q,一);l.偑(q,七,一,l.仡);l.仡=l.仡.saturating_add(1);l.三[q]-=丌;Some(仛)}fn
偑(&mut self,q:F,七:K,一:F,並:Z){self.丅[q].丨(一);self.七[F::from(七)-1].丨(一);self.仪[一]=並;}fn 兘(&mut self,q:F,並:Z,x:K,y:K)->M<事>{let l=self;let 世=l.伅(x,y)?;let
丒=l.倮(q,並)?;if!l.亯.test(丒){return None;}let 七=l.侵(丒);let 丵=l.map.且[q][丒];if 丵.contains(&(世 as K))&&!l.佟(q,七,世){return None;}let mut 丑=l.map.乗(丒,世);let
mut 估=None;for&丄 in 丵.iter().take_while(|&&丄|丄!=亜){let 丄=F::from(丄);let 乗=l.map.乗(丄,世);if 乗<丑&&l.佟(q,七,丄){丑=乗;估=Some(丄);}}let 估=估?;let 仛=l.偮(q,估);l.丅[q].clear(丒);l.七[F::from(七)-1].clear(丒);l.亯.clear(丒);l.偑(q,七,估,並);Some(仛)}fn
佞(&mut self,q:F,乁:O,x:K,y:K)->M<事>{let l=self;let 供=if 乁{l.丸.佛()}else{l.丸.伩()};let 一=l.伅(x,y)?;let 兢=l.map.丫.test(一);if!供||l.三[q]<亵||兢!=乁||!l.与[q].test(一)||!l.假(q,一)||!l.仜().test(一){return
None;}if 乁{l.乁.丨(一);}else{l.乥.丨(一);}l.三[q]-=亵;Some(事::侔)}}const 傺:C=1000000000;const 侏:C=0;const 僃:C=1;const 僴:C=2;impl I{fn read(伐:&str,丏:&str,丸:些,乀:Z,)->Result<I,乨>{let
mut 丫=J::new();let mut 乍=伐.lines();let 丶=侤(&mut 乍,"mine spot count")?;for _ in 0..丶{let[x,y]=仌(伖(&mut 乍,"a mine spot")?,"a mine spot")?;丫.push((佢(x)?,佢(y)?));}倩(乍,"the initial input")?;let
mut 乍=丏.lines();let mut 侯=[0i64;4];for(下,乲)in 侯.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侼]=仌(伖(&mut 乍,乲)?,乲)?;if 侼.abs()>傺{return
Err(format!("{}: {} is out of range",乲,侼));}*下=侼;}let mut 乹=G::P;let mut 丕=[G::P;2];let mut 丁=[G::P;2];for y in 0..Y{let 仦=伖(&mut 乍,"a map row")?.trim();if
仦.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,仦));}for(x,佇)in 仦.bytes().enumerate(){let 一=y*Y+x;match 佇{b'#'=>乹.丨(一),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亃=F::from(佇==b'X'||佇==b'x');丕[亃].丨(一);if 佇.is_ascii_uppercase(){丁[亃].丨(一);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佇 as char))}}}}let 儋=侤(&mut
乍,"building count")?;let mut 亖=J::new();for _ in 0..儋{let 仌=仌(伖(&mut 乍,"a building")?,"a building")?;亖.push(仌);}let 俘=侤(&mut 乍,"unit count")?;let mut 丅=J::new();for
_ in 0..俘{let 仌=仌(伖(&mut 乍,"a unit")?,"a unit")?;丅.push(仌);}倩(乍,"the turn's input")?;let 偌=亖.iter().find(|倏|倏[0]==0&&倏[1]==侏).ok_or("the bot's own HQ is not among the buildings")?;let
倹=侠(偌[2],偌[3],乹)?;let q=U.iter().position(|&伏|伏==倹).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倹))?;let mut 偢=G::P;for(x,y)in 丫{if
乹.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}偢.丨(y*Y+x);}let 侗=|亃:F|if 亃==0{q}else{1-q};let mut j=I{map:仁::冄(乹,偢),丸,与:[G::P;2],丁:[G::P;2],乁:G::P,乥:G::P,丅:[G::P;2],七:[G::P;3],亯:G::P,仪:[0;T],三:[0;2],丢:[0;2],丟:q,乀,仡:1,丝:None,仠:false,伶:[false;2],};for
亃 in 0..2{let 亱=侗(亃);j.与[亱]=丕[亃];j.丁[亱]=丁[亃];j.三[亱]=侯[2*亃];j.丢[亱]=侯[2*亃+1];}let mut 偉=G::P;for[亱,亐,x,y]in 亖{let 亃=偗(亱)?;let 一=侠(x,y,乹)?;if!丕[亃].test(一){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 偉.test(一){return Err(format!("two buildings at ({x}, {y})"));}偉.丨(一);match 亐{侏 if
一==U[侗(亃)]=>{}侏=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}僃=>j.乁.丨(一),僴=>j.乥.丨(一),_=>return Err(format!("unknown building type {}",亐)),}}let
mut 丰=G::P;let mut 佯=0u32;for[亱,並,七,x,y]in 丅{let 亃=偗(亱)?;let 一=侠(x,y,乹)?;if!丕[亃].test(一){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
丰.test(一){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 並=Z::try_from(並).map_err(|_|format!("unit id {} is out of range",並))?;if
丰.iter().any(|丛|j.仪[丛]==並){return Err(format!("two units have id {}",並));}丰.丨(一);j.丅[侗(亃)].丨(一);j.七[七 as F-1].丨(一);j.仪[一]=並;佯=佯.max(並);}if!丰.is_empty(){j.仡=佯.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佯))?;}j.亯=j.丅[q];j.仠=j.丁==[亞(j.与[0],U[0]),亞(j.与[1],U[1])];j.伶=[0,1].map(|q|j.
丢[q]==j.佭(q));Ok(j)}}fn 伖<'a>(乍:&mut Lines<'a>,乲:&str)->Result<&'a str,乨>{乍.next().ok_or_else(||format!("the text ends before {}",乲))}fn 倩(mut 乍:Lines<'_>,乲:&str)->Result<(),乨>{match
乍.find(|乇|!乇.trim().is_empty()){Some(乇)=>Err(format!("extra text after the end of {}: {:?}",乲,乇)),None=>Ok(()),}}fn 仌<const N:F>(乇:&str,乲:&str)->Result<[C;N],乨>{let
mut 亿=乇.split_whitespace();let mut 仫=[0i64;N];for 下 in&mut 仫{let 亥=亿.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乲,乇))?;*下=亥.parse().map_err(|_|format!("{}: {:?} is not an integer",乲,亥))?;}if
亿.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乲,乇));}Ok(仫)}fn 侤(乍:&mut Lines<'_>,乲:&str)->Result<F,乨>{let[丶]=仌(伖(乍,乲)?,乲)?;F::try_from(丶).ok().filter(|&丶|丶<=T).ok_or_else(||format!("{}: {} is out of range",乲,丶))}fn
佢(下:C)->Result<F,乨>{F::try_from(下).ok().filter(|&下|下<Y).ok_or_else(||format!("coordinate {} is off the map",下))}fn 侠(x:C,y:C,乹:G)->Result<F,乨>{let 一=佢(y)?*Y+佢(x)?;if
乹.test(一){return Err(format!("({x}, {y}) is a void cell"));}Ok(一)}fn 偗(亱:C)->Result<F,乨>{match 亱{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亱)),}}const
傤:C=15;const 僅:C=6;const 倀:C=10;const 僜:K=3;const 僭:O=false;const 傩:C=0;const fn 佫(q:F)->F{if q==0{1}else{T-2}}const fn 俖(亂:O,一:F)->F{if 亂{T-1-一}else{一}}fn
写(亂:O,丕:G)->J<F>{let mut 万:J<F> =丕.iter().collect();if 亂{万.reverse();}万}#[derive(Clone,Copy)]struct 临{乐:C,佡:C,倜:K,侰:C,佪:C,偃:C,佼:K,倛:C,倚:C,佚:C,伌:C,伜:C,乒:C,休:C,仨:C,仇:C,侀:O,佴:O,佫:C,}impl
临{const fn 亂(&self,q:F)->O{if q==1{self.侀}else{self.佴}}const 佘:临=临{乐:3,佡:2,倜:12,侰:4,佪:傤,偃:僅,佼:僜,倛:2,倚:2,佚:0,伌:0,伜:0,乒:0,休:0,仨:0,仇:0,侀:僭,佴:false,佫:傩,};const
fn 况(self,伌:C,伜:C,乒:C)->临{临{伌,伜,乒,..self}}const fn 冴(self,休:C,仨:C)->临{临{休,仨,..self}}}fn 佋(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 乵(j:&I,丒:G)->[K;T]{let mut
乛=[K::MAX;T];let 丗=j.map().丗;let mut 乡=丒&丗;let mut 丰=乡;let mut d=0u8;while!乡.is_empty(){for 一 in 乡.iter(){乛[一]=d;}let 丄=(乡.且()&丗).不(丰);丰|=丄;乡=丄;d=d.saturating_add(1);}乛}fn
儱(j:&I)->K{let 乛=乵(j,j.丙(0));j.丙(1).iter().map(|一|乛[一]).min().unwrap_or(K::MAX)}struct 付<'a>{乢:&'a 临,丂:F,专:[K;T],伝:[K;T],乃:G,举:G,丣:G,丫:G,丅:G,}impl 付<'_>{fn
丽<'a>(j:&I,乢:&'a 临)->付<'a>{let 丂=j.丟();let 乁=乵(j,j.丙(丂));let 专=乵(j,j.丙(1-丂));let 伝=乵(j,G::一(U[1-丂]));let 乃=j.map().丗.不(j.丙(0)|j.丙(1));let mut 举=G::P;for
一 in 乃.iter(){if 乁[一]<=专[一]{举.丨(一);}}付{乢,丂,专,伝,乃,举,丣:j.丙(丂),丫:j.map().丫,丅:j.丅(丂),}}fn 下(&self,一:F)->C{let l=self;let p=l.乢;let 乐=C::from((G::一(一).且()&l.乃).count());let
仄=p.倜;let 佡=C::from(仄)-C::from(l.专[一].min(仄));let 伏=if p.侰>0{C::from(l.伝[一].min(30))/p.侰}else{0};let 与=C::from((G::一(一).且()&l.丣).count());let 乇=if 与<=1{p.伜}else{0};let
乒=if l.丫.test(一){p.乒}else{0};let 乒=if 一==佫(l.丂)&&l.丫.test(一){乒+p.佫}else{乒};let 使=if 乐==0{p.休}else{0};let 仨=p.仨*(22-C::from(l.伝[一].min(22)));let 仇=p.仇*C::from((G::一(一).且()&l.丅).count());p.乐*乐+p.佡*佡-伏+p.伌*与-乇+乒-使+仨-仇}fn
丑(&self,丕:G)->M<F>{let 冔=self.乢.亂(self.丂);丕.iter().max_by_key(|&一|(self.下(一),伡(俖(冔,一))))}fn 侣(&mut self,一:F){let l=self;l.乃.clear(一);l.举.clear(一);l.丣.丨(一);l.丅.丨(一);}}fn
伿(j:&mut I,丘:L,万:&mut Vec<L>)->O{let 倄=j.乔(丘);if 倄{万.push(丘);}倄}fn 东(j:&mut I,丒:F,乞:F,万:&mut Vec<L>)->O{let Some((並,_))=j.仩(丒)else{return false;};let(x,y)=佋(乞);伿(j,L::亦{並,x,y},万)}fn
冧(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-倀}#[derive(Clone,Copy)]enum 乼{伤,仔{丩:K,丅:K},}fn 俗(j:&I,乢:&临,仚:乼)->J<L>{let mut 乜=j.clone();let
mut 丏=付::丽(j,乢);let mut 万=J::new();亰(&mut 乜,&mut 丏,&mut 万);match 仚{乼::伤=>兯(&mut 乜,&mut 丏,&mut 万),乼::仔{丩,丅}=>{儫(&mut 乜,&mut 丏,丩,丅,&mut 万)}}万}fn 亰(j:&mut
I,丏:&mut 付<'_>,万:&mut Vec<L>){let 丂=丏.丂;let mut 今:J<F> =J::new();loop{let 乆=j.亅(丂,1);let mut 件:M<(Z,F)> =None;for 丒 in 写(丏.乢.亂(丂),j.亢()){if 今.contains(&丒){continue;}let
仍=(G::一(丒).且()&丏.乃&乆).count();if 仍==0{今.push(丒);}else if 件.is_none_or(|(n,_)|仍<n){件=Some((仍,丒));}}let Some((_,丒))=件 else{break;};丏.丅.clear(丒);match 丏.丑(G::一(丒).且()&丏.乃&乆){Some(乞)if
东(j,丒,乞,万)=>丏.侣(乞),_=>{丏.丅.丨(丒);今.push(丒);}}}for 丒 in 今{if!j.亢().test(丒){continue;}let 世=[丏.举,丏.乃].into_iter().find_map(|丕|{丕.iter().min_by_key(|&一|{(j.map().乗(丒,一),俖(丏.乢.亂(丂),一),)})});if
let Some(世)=世{东(j,丒,世,万);}}}fn 兯(j:&mut I,丏:&mut 付<'_>,万:&mut Vec<L>){let 丂=丏.丂;let p=丏.乢;let h=(p.佪-C::from(j.乀())).max(p.偃);let 冚=(C::from(儱(j))-p.倛).max(0)/p.倚.max(1)+p.佚;loop{let
三=j.三(丂);let 丅=j.俘(丂)as C;let 仹=C::from(丏.举.count());let 一=丏.丑(j.伹(丂)&丏.乃&j.亅(丂,1));let 側=冧(h,(仹/(丅+1)).min(冚));let 倔=一.is_some()&&三>=倀&&側>0;let 偄=4*h-亵;let
乒=偅(j,丏);let 儐=乒.is_some()&&三>=亵&&偄>0;if 儐&&(!倔||偄>=側){let(x,y)=佋(乒.unwrap_or_default());if 伿(j,L::亶{x,y},万){continue;}break;}let Some(一)=一.filter(|_|倔)else{break;};let(x,y)=佋(一);if!伿(j,L::井{七:1,x,y},万){break;}丏.侣(一);}}fn
偅(j:&I,丏:&付<'_>)->M<F>{let 丂=丏.丂;(j.map().丫&j.丁(丂)&j.仜()).iter().filter(|&乒|丏.专[乒]>丏.乢.佼).min_by_key(|&乒|{(j.map().乗(U[丂],乒),俖(丏.乢.亂(丂),乒),)})}fn 儫(j:&mut
I,丏:&mut 付<'_>,丩:K,丅:K,万:&mut Vec<L>,){let 丂=丏.丂;for _ in 0..丩{let Some(乒)=偅(j,丏)else{break;};let(x,y)=佋(乒);if!伿(j,L::亶{x,y},万){break;}}for _ in 0..丅{let
Some(一)=丏.丑(j.伹(丂)&丏.乃&j.亅(丂,1))else{break;};let(x,y)=佋(一);if!伿(j,L::井{七:1,x,y},万){break;}丏.侣(一);}}fn 亣(j:&I)->O{if j.丝().is_some(){return false;}let 丂=j.丟();let
三=j.三(丂);let 为=仿::丽(j,丂,true);j.丙(1-丂).iter().any(|一|为.丌[一]<=三)}#[derive(Clone,Copy)]struct 乌{争:K,仚:乼,}const 俜:K=K::MAX;const 傄:[乼;8]=[乼::伤,乼::仔{丩:0,丅:0},乼::仔{丩:0,丅:1},乼::仔{丩:0,丅:2},乼::仔{丩:0,丅:俜,},乼::仔{丩:1,丅:0},乼::仔{丩:1,丅:1},乼::仔{丩:1,丅:俜,},];struct
俣<'a>{丼:&'a[临],伸:临,之:乌,仈:M<也>,冀:伦,}impl 俣<'_>{fn 乢(&self,东:乌)->&临{&self.丼[F::from(东.争)%self.丼.len()]}fn 丆(&self,j:&I,东:乌)->J<L>{俗(j,self.乢(东),东.仚)}}fn
俇(j:&I,丂:F)->Q{let mut hash:Q=0xcbf29ce484222325;let mut 侹=|亥:Q|hash=(hash^亥).wrapping_mul(0x0100000001b3);for(冕,乴)in[j.丙(丂),j.丅(丂),j.丩()].into_iter().enumerate(){for
一 in 乴.iter(){侹(((冕 as Q)<<8)|一 as Q);}侹(0xff);}侹(j.三(丂)as Q);hash}enum 仗{企{乱:F,亊:F,乄:他,佻:Z,},}enum 仯{俶,俞,}struct 亄{亲:仗,丼:J<临>,伸:临,上:J<乌>,佨:J<Q>,伙:F,两:Z,佈:仯,优:O,}impl
亄{fn 丽(亲:仗,丼:J<临>,伸:临)->亄{亄{亲,丼,伸,上:J::new(),佨:J::new(),伙:0,两:0,佈:仯::俶,优:false,}}fn 冶(mut self,佈:仯)->亄{self.佈=佈;self}fn 六(&mut self,j:&I)->O{let l=self;let
冇=matches!(l.亲,仗::企{..});let 兮=!冇&&l.两>0&&l.伙>=l.佨.len();if!l.优&&(兮||亣(j)){l.优=true;}!l.优}fn 両(&mut self){self.优=true;}fn 丏(&mut self,j:&I,仈:M<也>)->J<L>{let
l=self;if l.两==0&&matches!(l.亲,仗::企{..}){let 丂=j.丟();let 僿=match l.佈{仯::俶=>false,仯::俞=>丂==1,};if 僿{let 亂=兖(j,丂);for 乢 in l.丼.iter_mut(){if 丂==1{乢.侀=亂;}else{乢.佴=亂;}}}}let
倢=俣{丼:&l.丼,伸:l.伸,之:乌{争:0,仚:乼::伤,},仈,冀:伦::傎,};let 丂=j.丟();let 兣=l.佨.get(l.伙)==Some(&俇(j,丂));let 優=matches!(l.亲,仗::企{佻,..}if 佻>0&&j.乀()>=佻);if!兣||優{let first=l.两==0;l.上=match
l.亲{仗::企{乱,亊,乄,..}=>{let 乄=&乄;let 之=僙;let mut 丞=上(j,&l.丼,之,乱,亊,仈,乄,);丞.resize(乱,之);丞}};l.佨=match l.亲{仗::企{..}=>冈(j,&l.丼,&l.上),};l.伙=0;l.两+=1;}let 东=l.上.get(l.伙).copied().unwrap_or(倢.之);l.伙+=1;倢.丆(j,东)}}fn
冈(j:&I,丼:&[临],上:&[乌])->J<Q>{let 丂=j.丟();let mut 值=J::with_capacity(上.len());let mut 亴=j.clone();for&东 in 上{if 亴.丝().is_some(){break;}值.push(俇(&亴,丂));亴=侘(&亴,&丆(&亴,丼,东));}值}const
僵:C=3;struct 伦{乱:C,}impl 伦{const 傎:伦=伦{乱:僵};}fn 丞(j:&I,丒:G)->[K;T]{let 丗=j.map().丗;let mut 乛=[K::MAX;T];let mut 乡=丒&丗;let mut 丰=乡;let mut d=0u8;while!乡.is_empty(){for
一 in 乡.iter(){乛[一]=d;}let 丄=(乡.且()&丗).不(丰);丰|=丄;乡=丄;d=d.saturating_add(1);}乛}fn 冫(j:&I,q:F)->C{let 丣=丞(j,j.丁(q));let 专=丞(j,j.丁(1-q));j.map().丗.iter().map(|一|match
丣[一].cmp(&专[一]){_ if 丣[一]==K::MAX=>0,俛=>2,俙=>1,俚=>0,}).sum()}const 僞:[临;27]=丼();const 僙:乌=乌{争:16,仚:乼::伤,};const fn 丼()->[临;27]{let 伌=[0,2,4];let 伜=[0,3,6];let
仨=[0,1,2];let mut 万=[临::佘;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 休=if g>0||t>0{4}else{0};万[i]=临::佘.况(伌[g],伜[t],0).冴(休,仨[w]);i+=1;}万}#[derive(Default)]struct
侕{丕:C,丢:C,三:C,乶:C,丮:C,佉:C,为:C,任:C,}#[derive(Clone,Copy)]struct 他{丕:C,丢:C,三:C,丮:C,乶:C,佉:C,为:C,任:C,乪:C,侞:O,乎:五,}#[derive(Clone,Copy,PartialEq)]enum 五{俰,俢(侌),侍{仄:C},仮(仮),保,}fn
军(j:&I,q:F)->[K;T]{let 丣=乵(j,G::一(U[q]));let 专=乵(j,G::一(U[1-q]));let mut 享=G::P;let mut 举=G::P;for c in j.map().丗.iter(){if 丣[c]==K::MAX||专[c]==K::MAX{continue;}if
丣[c]==专[c]{享.丨(c);}if 丣[c]<=专[c]{举.丨(c);}}let d=乵(j,享);let mut 万=[K::MAX;T];for c in 举.iter(){万[c]=d[c];}万}fn 儇(j:&I,q:F,享:&[K;T])->C{let d=乵(j,j.丁(q));(0..T).filter(|&c|享[c]!=K::MAX&&d[c]!=K::MAX).map(|c|match
d[c].cmp(&享[c]){俛=>2,俙=>1,俚=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仮{僑,}impl 仮{fn 们(self,a:C,b:C,d:C)->C{let 价=(a-b).abs()/2;match self{仮::僑=>a.min(d/2),}}}fn
儮(j:&I,q:F,侨:仮)->[C;T]{let 丣=乵(j,G::一(U[q]));let 专=乵(j,G::一(U[1-q]));let d=C::from(丣[U[1-q]]);let mut 万=[0;T];for c in 0..T{if 丣[c]!=K::MAX&&专[c]!=K::MAX{万[c]=侨.们(C::from(丣[c]),C::from(专[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侌{僮(C),}impl 侌{fn 们(self,价:C)->C{match self{侌::僮(买)=>(买-价).max(0).pow(2),}}}type 体=[C;4];fn 冁(j:&I,q:F)->[C;T]{struct 俥{丁:G,伱:[佌;T],仞:[佌;T],从:[C;T],丮:[C;T],侃:佌,}fn
來(d:&mut 俥,v:F){d.侃+=1;d.伱[v]=d.侃;d.仞[v]=d.侃;d.从[v]=1;for w in(G::一(v).且()&d.丁).iter(){if d.伱[w]==0{來(d,w);d.从[v]+=d.从[w];d.仞[v]=d.仞[v].min(d.仞[w]);if
d.仞[w]>=d.伱[v]{d.丮[v]+=d.从[w];}}else{d.仞[v]=d.仞[v].min(d.伱[w]);}}}let mut d=俥{丁:j.丁(q),伱:[0;T],仞:[0;T],从:[0;T],丮:[0;T],侃:0,};let 丬=U[q];if d.丁.test(丬){來(&mut
d,丬);}d.丮[丬]=0;d.丮}fn 冃(j:&I,q:F)->侕{let 丁=j.丁(q);let 丮=冁(j,q);let 伝=乵(j,G::一(U[1-q]));let mut 万=侕{丕:C::from(丁.count()),丢:j.丢(q),三:j.三(q),为:C::MAX,任:冫(j,q)/2,..侕::default()};for
一 in 丁.iter(){if 丮[一]>0{万.乶+=1;万.丮=万.丮.max(丮[一]);}if 一!=U[q]&&(G::一(一).且()&丁).count()<=1{万.佉+=1;}万.为=万.为.min(C::from(伝[一]));}万}fn 冩(j:&I,q:F,乄:&他,伷:G)->C{let
伵=C::from((j.丙(q)&伷).count());let s=冃(j,q);let o=乄;o.丕*s.丕+o.丢*s.丢+o.三*s.三-o.丮*s.丮-o.乶*s.乶-o.佉*s.佉-o.为*s.为.min(30)+o.任*s.任+o.乪*伵}fn 佳(j:&I)->G{伧::仢(j).佳()}fn
兓(j:&I)->G{let 丣=乵(j,G::一(U[0]));let 专=乵(j,G::一(U[1]));let mut 乾=G::P;for c in j.map().丗.iter(){if 丣[c]!=K::MAX&&专[c]!=K::MAX&&丣[c].abs_diff(专[c])<=2{乾.丨(c);}}乾}fn
仸(j:&I)->[C;T]{let a=乵(j,G::一(U[0]));let b=乵(j,G::一(U[1]));let mut 万=[C::MAX;T];for c in 0..T{if a[c]!=K::MAX&&b[c]!=K::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伃{乪:G,乾:G,争:[C;T],仸:[C;T],乡:G,享:[K;T],}impl 伃{fn 仢(j:&I,乄:&他)->伃{let 倿=matches!(乄.乎,五::俰);let mut 争=[0;T];if let 五::俢(儜)=乄.乎{for(w,价)in 争.iter_mut().zip(仸(j)){*w=if
价==C::MAX{0}else{儜.们(价)};}}if let 五::仮(侨)=乄.乎{争=儮(j,j.丟(),侨);}let(其,乡)=match 乄.乎{五::侍{..}=>{let r=仸(j);let mut f=G::P;for(c,&价)in r.iter().enumerate(){if
价==0{f.丨(c);}}(r,f)}_=>([C::MAX;T],G::P),};伃{争,仸:其,乡,享:if 乄.乎==五::保{军(j,j.丟())}else{[K::MAX;T]},乪:if 乄.乪!=0||倿{伧::仢(j).佳()}else{G::P},乾:if 倿{兓(j)}else{G::P},}}}fn
伒(j:&I,q:F,乄:&他,乧:伃)->体{let 伛=冩(j,q,乄,乧.乪);match 乄.乎{五::俢(_)|五::仮(_)=>{let 丁=j.丁(q);let 冲:C=丁.iter().map(|c|乧.争[c]).sum();[C::from(丁.count()),冲,伛,0]}五::侍{仄}=>{let
丁=j.丁(q);let d=乵(j,丁);let 儭:C=乧.乡.iter().map(|c|C::from(d[c]).min(仄)).sum();[C::from(丁.count()),-儭,伛,0]}五::保=>[C::from(j.丁(q).count()),儇(j,q,&乧.享),伛,0,],五::俰=>{let
丙=j.丙(q);let 乪=C::from((丙&乧.乪).count());let 乾=C::from((丙&乧.乾).count());match 乄.乎{_=>[C::from(j.丁(q).count()),乪,乾,伛],}}}}fn 侘(j:&I,丆:&[L])->I{let mut 丄=j.clone();丄.侾(丆);if
丄.丝().is_none(){丄.侾(&[]);}丄}fn 丆(j:&I,丼:&[临],东:乌)->J<L>{俗(j,&丼[F::from(东.争)%丼.len()],东.仚,)}fn 偒(j:&I,丼:&[临],上:&[乌],之:乌,乱:F,)->I{let mut 亴=j.clone();for
丏 in 0..乱{if 亴.丝().is_some(){break;}let 东=上.get(丏).copied().unwrap_or(之);亴=侘(&亴,&丆(&亴,丼,东));}亴}fn 冏(j:&I,丼:&[临],侞:O)->J<(乌,J<L>)>{let mut 万:J<(乌,J<L>)>
=J::new();for 争 in 0..丼.len().min(F::from(K::MAX)){for&仚 in&傄{let 东=乌{争:争 as K,仚,};let c=丆(j,丼,东);if!万.iter().any(|(_,丛)|*丛==c){万.push((东,c));}}}万}fn 儅(j:&I,丼:&[临],之:乌,乱:F,亊:F,仈:M<也>,乄:&他,)->J<乌>{let
丂=j.丟();let 伽=||仈.is_some_and(|t|也::now()>=t);let 乧=伃::仢(j,乄);let 亾=|上:&[乌]|伒(&偒(j,丼,上,之,乱),丂,乄,乧);let mut 丑:(体,J<乌>)=(亾(&[]),J::new());let mut 乡:J<(I,J<乌>)>
=vec![(j.clone(),J::new())];for 償 in 0..乱{let mut 仅:J<(体,I,J<乌>)> =J::new();let mut 丰:HashMap<Q,F> =HashMap::new();for(偈,上)in&乡{if 伽(){break;}for(东,c)in
冏(偈,丼,乄.侞){let 丄=侘(偈,&c);let mut 侢=上.clone();侢.push(东);let v=伒(&丄,丂,乄,乧);let 伒=俇(&丄,丂);match 丰.get(&伒){Some(&串)if 仅[串].0>=v=>{}Some(&串)=>仅[串]=(v,丄,侢),None=>{丰.insert(伒,仅.len());仅.push((v,丄,侢));}}}}if
仅.is_empty(){break;}仅.sort_by(|a,b|b.0 .cmp(&a.0));仅.truncate(亊);let 介=償+1==乱||伽();for(i,(_,_,上))in 仅.iter().take(if 介{亊}else{1}).enumerate(){if i>0&&伽(){break;}let
v=亾(上);if v>丑.0{丑=(v,上.clone());}}if 介{break;}乡=仅.into_iter().map(|(_,s,p)|(s,p)).collect();}丑.1}fn 上(j:&I,丼:&[临],之:乌,乱:F,兑:F,仈:M<也>,乄:&他,)->J<乌>{let 丂=j.丟();let
乧=伃::仢(j,乄);let 亾=|上:&[乌]|伒(&偒(j,丼,上,之,乱),丂,乄,乧);let mut 丑:(体,J<乌>)=(亾(&[]),J::new());let mut 亊=2;loop{let 丳=儅(j,丼,之,乱,亊,仈,乄);let v=亾(&丳);if v>丑.0{丑=(v,丳);}let
伽=仈.is_some_and(|t|也::now()>=t);if 伽||(仈.is_none()&&亊>=兑){break;}亊*=2;}丑.1}const 僦:Z=7;fn 偍(q:F,亂:O)->临{临{佼:K::MAX,仇:2,佪:18,佚:0,侀:亂&&q==1,佴:亂&&q==0,..临::佘}}fn
做(j:&I,丂:F,亂:O)->C{let mut j=j.clone();let 乁=偍(丂,亂);let 专=偍(1-丂,false);loop{if j.丝().is_some()||j.乀()>=僦||亣(&j){break;}let 乢=if j.丟()==丂{&乁}else{&专};let
丆=俗(&j,乢,乼::伤);j.侾(&丆);}let 丣=乵(&j,j.丁(丂));let 丛=乵(&j,j.丁(1-丂));let mut 仵=0;for c in j.map().丗.iter(){match 丣[c].cmp(&丛[c]){俛=>仵+=1,俚=>仵-=1,俙=>{}}}仵}fn
兖(j:&I,丂:F)->O{做(j,丂,true)>=做(j,丂,false)}const 傣:F=4+12;fn 乱(侱:impl BufRead,mut 佸:impl Write,mut 侜:impl FnMut(&str,&str,Z,也)->乨,)->Result<(),乨>{let mut
乍=俱{偖:侱};let Some(first)=乍.乇()?else{return Ok(());};let mut 伐=format!("{first}\n");乍.take(丶(&first,"mine spot count")?,&mut 伐)?;let mut 丏=0;loop{let Some(first)=乍.乇()?else{return
Ok(());};let 乓=也::now();丏+=1;let mut 交=format!("{first}\n");乍.take(傣-1,&mut 交)?;for 乲 in["building count","unit count"]{let 乇=乍.偘()?;let n=丶(&乇,乲)?;交.push_str(&乇);交.push('\n');乍.take(n,&mut
交)?;}let 侜=侜(&伐,&交,丏,乓);writeln!(佸,"{}",侜).and_then(|()|佸.flush()).map_err(|仳|format!("turn {}: cannot write the answer: {}",丏,仳))?;}}struct 俱<R>{偖:R,}impl<R:BufRead>俱<R>{fn
乇(&mut self)->Result<M<乨>,乨>{let mut 乇=乨::new();match self.偖.read_line(&mut 乇){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(乇.trim_end_matches(['\r','\n']).to_string())),Err(仳)=>Err(format!("cannot read input: {}",仳)),}}fn
偘(&mut self)->Result<乨,乨>{self.乇()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,交:&mut String)->Result<(),乨>{for
_ in 0..n{交.push_str(&self.偘()?);交.push('\n');}Ok(())}}fn 丶(乇:&str,乲:&str)->Result<F,乨>{match 乇.trim().parse::<F>(){Ok(n)if n<=傹=>Ok(n),_=>Err(format!("bad {} {:?}",乲,乇)),}}const
傹:F=144;const 僰:C=3;const 傫:C=2;const 傽:F=16;fn 八(j:&I,万:&mut Vec<L>){let q=j.丟();let mut 亲=俹{s:j.clone(),q,丷:1-q,世:U[1-q],佩:U[q],丏:j.乀(),万,};亲.佄();}struct
俹<'a>{s:I,q:F,丷:F,世:F,佩:F,丏:Z,万:&'a mut Vec<L>,}fn 侇(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 侺(並:Z,一:F)->L{let(x,y)=侇(一);L::亦{並,x,y}}fn 偱(七:K,一:F)->L{let(x,y)=侇(一);L::井{七,x,y}}impl
俹<'_>{fn 佄(&mut self){let l=self;if l.仝(){return;}l.亰();if l.仝(){return;}l.亖();l.冡();}fn 乛(&self,丒:F,乞:F)->C{C::from(self.s.map().乗(丒,乞))}fn 乔(&mut self,丘:L)->O{let
乫=self.s.乔(丘);if 乫{self.万.push(丘);}乫}fn 伞(&self,丿:&I)->O{丿.丝()==Some(习::于(self.q))}fn 仝(&mut self)->O{let l=self;if l.s.丝().is_some(){return false;}for
一 in l.s.亢().iter(){if l.乛(一,l.世)!=1{continue;}let Some((並,_))=l.s.仩(一)else{continue;};let 丘=侺(並,l.世);let mut 丿=l.s.clone();if 丿.乔(丘)&&l.伞(&丿){return l.乔(丘);}}let
Some(乕)=l.儒()else{return false;};let mut 丿=l.s.clone();if!乕.iter().all(|&丘|丿.乔(丘))||!l.伞(&丿){return false;}for 丘 in 乕{l.乔(丘);}true}fn 儒(&self)->M<J<L>>{if
self.內(){debug_assert!(self.偞().is_none());return None;}self.偞()}fn 內(&self)->O{let l=self;let 三=l.s.三(l.q);let mut 丯=l.s.丁(l.q);let mut 丞=0;while!丯.test(l.世){丞+=1;let
倴=丯|丯.且();if 10*丞>三||倴==丯{return true;}丯=倴;}false}fn 偞(&self)->M<J<L>>{let l=self;const 俨:C=C::MAX;let 亁=l.s.丸().亮();let 乆:J<G> =(1..=亁).map(|七|l.s.亅(l.q,七)).collect();let
仲=|一:F|{乆.iter().position(|乴|乴.test(一)).map(|丈|(丈 as K+1,10*(丈 as C+1)))};let 丁=l.s.丁(l.q);let mut 丌=[俨;T];let mut 久=[F::MAX;T];let mut 乫=[false;T];for
一 in 丁.iter(){丌[一]=0;}loop{let mut 丄:M<F> =None;for 一 in 0..T{if!乫[一]&&丌[一]<俨&&丄.is_none_or(|n|丌[一]<丌[n]){丄=Some(一);}}let Some(一)=丄 else{break;};if 丌[一]>l.s.三(l.q){break;}乫[一]=true;if
一==l.世{break;}for&丵 in&l.s.map().且[0][一]{if 丵==亜{break;}let 丵=F::from(丵);if 乫[丵]||丁.test(丵){continue;}let Some((_,亘))=仲(丵)else{continue;};if 丌[一]+亘<丌[丵]{丌[丵]=丌[一]+亘;久[丵]=一;}}}if
丌[l.世]>l.s.三(l.q){return None;}let mut 乕=J::new();let mut 一=l.世;while!丁.test(一){let(七,_)=仲(一)?;乕.push(偱(七,一));一=久[一];}乕.reverse();Some(乕)}fn 亟(&self,丱:&I)->C{let(丂,仧)=(self.q,self.丷);let
久=&self.s;let 丶=|乴:G|C::from(乴.count());let 与=丶(丱.丙(丂))-丶(久.丙(丂));let 侁=丶(久.丙(仧))-丶(丱.丙(仧));let 佱=丶(久.丁(仧))-丶(丱.丁(仧));let 佮=久.伕(仧)-丱.伕(仧);let 丩=丶(久.丩()&久.丙(仧))-丶(丱.丩()&丱.丙(仧));12*与+20*侁+8*(佱-侁).max(0)+5*佮+25*丩}fn
偣(&self,一:F)->C{let l=self;let 乒=l.s.map().丫.test(一);if 乒&&l.s.丸().佛()&&!l.s.丙(l.q).test(一){20}else{0}}fn 倪(&self,丐:C)->O{let l=self;l.s.丅(l.丷).iter().any(|一|l.乛(一,l.佩)<=丐)}fn
亰(&mut self){let l=self;let mut 丅:J<(C,F)> =l.s.亢().iter().map(|一|(l.乛(一,l.世),一)).collect();丅.sort_unstable();for(亻,一)in 丅{if l.s.丝().is_some(){return;}let
Some((並,七))=l.s.仩(一)else{continue;};let 乆=l.s.亅(l.q,七);let 丵=l.s.map().且[l.q][一];let mut 丑:M<(C,F)> =None;for&丄 in 丵.iter().take_while(|&&丄|丄!=亜){let 丄=F::from(丄);if!乆.test(丄){continue;}let
mut 丿=l.s.clone();if!丿.乔(侺(並,丄)){continue;}let 下=if l.伞(&丿){100000}else{l.亟(&丿)+10*(亻-l.乛(丄,l.世))+l.偣(丄)};if 丑.is_none_or(|(买,_)|下>买){丑=Some((下,丄));}}if
let Some((下,丄))=丑{if 下>0{l.乔(侺(並,丄));}}}}fn 亖(&mut self){let l=self;if l.s.丝().is_some(){return;}if l.倪(僰){l.冝();}else{l.丩();}}fn 冝(&mut self){let l=self;if!l.s.丸().伩()||l.s.三(l.q)<亵{return;}let
丵=l.s.map().且[l.q][l.佩];let 丕:J<F> =丵.iter().take_while(|&&一|一!=亜).map(|&一|F::from(一)).collect();let 乁=l.s.丙(l.q);if 丕.iter().any(|&一|乁.test(一)&&l.s.书().test(一)){return;}for
一 in 丕{let(x,y)=侇(一);if l.乔(L::亚{x,y}){return;}}}fn 丩(&mut self){let l=self;if!l.s.丸().佛(){return;}while l.s.三(l.q)>=亵{let 乃=l.s.map().丫&l.s.丙(l.q)&l.s.丁(l.q)&l.s.仜();let
Some(一)=乃.iter().min_by_key(|&一|(l.乛(一,l.佩),一))else{return;};let(x,y)=侇(一);if!l.乔(L::亶{x,y}){return;}}}fn 冡(&mut self){let l=self;let 偙=if l.丏<=3{0}else{5};for
_ in 0..傽{if l.s.丝().is_some(){return;}let 三=l.s.三(l.q);if 三<10{return;}let 兀=l.倪(傫);let 丯=l.s.伹(l.q);let mut 丑:M<(C,L)> =None;let mut 俊:M<(C,L)> =None;let
mut 倌=G::P;for 七 in 1..=l.s.丸().亮(){let 乆=l.s.亅(l.q,七);let 仍=(丯&乆).不(倌);倌=乆;let 亘=10*C::from(七);if 亘>三{continue;}for 一 in 仍.iter(){let 丘=偱(七,一);let mut
丿=l.s.clone();if!丿.乔(丘){continue;}let 丧=丿.三(l.q);let 丢=丿.丢(l.q);let 佮=l.s.伕(l.丷)-丿.伕(l.丷);let 僽=if 佮>0&&兀{丧+丢>=0}else{丢>=0&&(丧>=偙||佮>0)};if!僽{continue;}let
亟=l.亟(&丿);let 下=亟+l.偣(一)-6*l.乛(一,l.世)-10*(C::from(七)-1);if 亟>0{if 丑.is_none_or(|(买,_)|下>买){丑=Some((下,丘));}}else if 丢>=3&&丧>=偙+10&&七==1{if 俊.is_none_or(|(买,_)|下>买){俊=Some((下,丘));}}}}let
Some((_,丘))=丑.or(俊)else{return;};if!l.乔(丘){return;}}}}fn 儷(j:&I,万:&mut Vec<L>){万.clear();八(j,万);}const 乳:C=C::MAX;const 傼:F=8;struct 仿{丌:[C;T],久:[K;T],}fn
佣(j:&I,q:F,亰:O,世:F)->C{倝(j,q,互(j,q,亰),世)}fn 倝(j:&I,q:F,互:G,世:F)->C{let mut 丌=乳;伊(j,q,互,|东,丽|{if 丽.test(世){丌=10*东 as C;}丌!=乳});丌}fn 倞(j:&I,q:F,互:G,世:F,丐:C,)->C{let
mut 丌=乳;伊(j,q,互,|东,丽|{if 10*东 as C>丐{return true;}if 丽.test(世){丌=10*东 as C;}丌!=乳});丌}fn 兰(j:&I,q:F,互:G,中:C,世:F,丐:C,)->(G,C){let mut 亣=G::P;let mut 丌=乳;伊(j,q,互,|东,丽|{let
串=10*东 as C;if 串>中&&(串>丐||丌!=乳){return true;}if 串<=中{亣|=丽;}if 串<=丐&&丌==乳&&丽.test(世){丌=串;}丌!=乳&&串+10>中});(亣.不(j.丁(q)),丌)}fn 借(j:&I,q:F,亰:O,世:F,丐:C,)->C{倞(j,q,互(j,q,亰),世,丐)}fn
共(j:&I,q:F,互:G,中:C)->G{let mut 亣=G::P;伊(j,q,互,|东,丽|{if 10*东 as C>中{return true;}亣|=丽;false});亣.不(j.丁(q))}fn 儔(j:&I,q:F,互:G)->[C;T]{let mut 仱=[乳;T];伊(j,q,互,|东,丽|{for
一 in 丽.iter(){仱[一]=10*东 as C;}false});仱}fn 儯(j:&I,q:F,亗:F,丐:C)->M<F>{const 俯:F=40;if 丐/10>=俯 as C{let 为=仿::丽(j,q,false);if 为.丌[亗]==乳||为.丌[亗]>丐{return None;}return
为.path(亗).first().copied();}let mut 倾=[G::P;俯];let mut 丳=None;伊(j,q,G::P,|东,丽|{if 10*东 as C>丐{return true;}倾[东]=丽;if 丽.test(亗){丳=Some(东);}丳.is_some()});let
mut 丞=丳?;let mut 一=亗;while 丞>0{let 亘=F::from(偀(j,q,一)?);let 久=丞.checked_sub(亘)?;if 久==0{return Some(一);}一=(G::丵(一)&倾[久]).iter().next()?;丞=久;}None}fn 互(j:&I,q:F,亰:O)->G{if
亰&&q==j.丟(){j.亢()}else{G::P}}fn 伊(j:&I,q:F,互:G,mut 來:impl FnMut(F,G)->O,){let 亁=j.丸().亮();let mut 仲=[G::P;3];let mut 亅=[G::P;3];let mut 丰=G::P;let 伬=j.佦(q);for
七 in 1..=亁{let 乴=伬[F::from(七)-1];亅[F::from(七)-1]=乴;仲[F::from(七)-1]=乴.不(丰);丰|=乴;}let mut 乐=[j.丁(q),G::P,G::P,G::P];let 兙=互&j.丅(q);for 七 in 1..=亁{let 冗=兙&j.仐(七);乐[0]|=冗.且()&亅[F::from(七)-1];}let[mut
乮,mut 佷,mut 侅,mut 俔]=乐;let mut 乫=G::P;for 东 in 0..{let 丽=乮.不(乫);if 來(东,丽){return;}乫|=丽;let 丄=丽.且().不(乫);佷|=丄&仲[0];侅|=丄&仲[1];俔|=丄&仲[2];(乮,佷,侅,俔)=(佷,侅,俔,G::P);if
丽.is_empty()&&乮.不(乫).is_empty()&&佷.不(乫).is_empty()&&侅.不(乫).is_empty(){break;}}}impl 仿{fn 丽(j:&I,q:F,亰:O)->仿{let 亁=F::from(j.丸().亮());let mut 乆=[G::P;3];let
伬=j.佦(q);乆[..亁].copy_from_slice(&伬[..亁]);let 丁=j.丁(q);let 且=&j.map().且[0];let mut 丌=[乳;T];let mut 久=[亜;T];let mut 乐=[G::P;4];for 一 in 丁.iter(){丌[一]=0;}乐[0]=丁;if
亰&&q==j.丟(){for 丒 in j.亢().iter(){let Some(七)=j.冦(丒)else{continue;};let 丞=G::一(丒).且()&乆[F::from(七)-1];for 一 in 丞.iter(){丌[一]=0;}乐[0]|=丞;}}let mut 偠=G::P;let
mut 丧=乐[0].count();let mut 东=0;while 丧>0{let 亻=乐[东%4];乐[东%4]=G::P;for 一 in 亻.iter(){丧-=1;偠.丨(一);for&丄 in&且[一]{if 丄==亜{break;}let 丄=F::from(丄);if 偠.test(丄)||丁.test(丄){continue;}let
Some(七)=乆[..亁].iter().position(|乴|乴.test(丄))else{continue;};let 俕=丌[一]+10*(七 as C+1);if 俕<丌[丄]{if 丌[丄]==乳{丧+=1;}else{乐[(丌[丄]/10)as F%4].clear(丄);}乐[(俕/10)as
F%4].丨(丄);丌[丄]=俕;久[丄]=一 as K;}}}东+=1;}仿{丌,久}}fn path(&self,世:F)->J<F>{let mut path=J::new();if 世>=T||self.丌[世]==乳{return path;}let mut 一=世;while self.久[一]!=亜{path.push(一);一=F::from(self.久[一]);}path.reverse();path}}struct
住{丆:J<L>,丌:C,}fn 偀(j:&I,q:F,一:F)->M<K>{(1..=j.丸().亮()).find(|&七|j.佟(q,七,一))}fn 兵(乜:&mut I,丂:F,亗:F,中:C,丆:&mut Vec<L>,予:&mut i64,)->O{loop{if 乜.丝()==Some(习::于(丂)){return
true;}if 乜.丙(丂).test(亗)&&乜.丁(丂).test(亗){return true;}let Some(一)=儯(乜,丂,亗,中-*予)else{return false;};let Some(七)=偀(乜,丂,一)else{return false;};let 丘=L::井{七,x:(一%Y)as
K,y:(一/Y)as K,};if!乜.乔(丘){return false;}*予+=10*C::from(七);丆.push(丘);}}fn 倉(j:&I,丂:F,儶:&[F],中:C)->M<住>{let mut 乜=j.clone();let mut 丆=J::new();let mut 予=0;for&亗
in 儶{if!兵(&mut 乜,丂,亗,中,&mut 丆,&mut 予){return None;}}(予<=中).then_some(住{丆,丌:予,})}fn 冢(j:&I,丂:F,世:F)->C{let 丗=j.map().丗;let 丙=j.丙(丂)&丗;let 你=|mut 么:G|loop{let
丄=么|(么.且()&丙);if 丄==么{return 么;}么=丄;};let mut 么=你(j.丁(丂));let mut 丞=0;while!么.test(世){let 丽=么.且().不(么)&丗;if 丽.is_empty(){return C::MAX/20;}么=你(么|丽);丞+=1;}丞}fn
価(j:&I,世:F,中:C)->M<住>{if 中<0||j.丝().is_some()||世>=T||j.map().乹.test(世){return None;}let 丂=j.丟();if j.丙(丂).test(世)&&j.丁(丂).test(世){return Some(住{丆:J::new(),丌:0,});}if
10*冢(j,丂,世)>中{return None;}let mut 丑=倉(j,丂,&[世],中);let first=仿::丽(j,丂,false);let mut 书:J<F> =(j.书()&j.丙(1-丂)).iter().filter(|&乥|乥!=世&&first.丌[乥]!=乳).collect();书.sort_by_key(|&乥|(j.map().乗(乥,世),乥));书.truncate(傼);for
乥 in 书{if let Some(乕)=倉(j,丂,&[乥,世],中){if 丑.as_ref().is_none_or(|买|乕.丌<买.丌){丑=Some(乕);}}}丑}const 傻:F=20000;#[derive(Clone)]struct 仼{丆:J<L>,丌:C,丕:C,丅:C,亖:C,丢:C,业:C,}#[derive(Default)]struct
侎(Q);impl std::hash::Hasher for 侎{fn finish(&self)->Q{self.0^(self.0>>29)}fn write(&mut self,儎:&[K]){let mut 亿=儎.chunks_exact(8);for 亥 in&mut 亿{let mut
倨=[0u8;8];倨.copy_from_slice(亥);self.write_u64(Q::from_le_bytes(倨));}for&儍 in 亿.remainder(){self.write_u64(Q::from(儍));}}fn write_u64(&mut self,亥:Q){self.0=(self.0
.rotate_left(5)^亥).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,亥:F){self.write_u64(亥 as Q);}}struct 侐{丕:C,丅:C,亖:C,}fn 倸(j:&I,q:F)->侐{let
丁=j.丁(q);let 丅=j.丅(q)&丁;let 下=偳(j,丅);侐{丕:C::from(丁.count()),丅:下,亖:C::from(((j.丩()|j.书())&丁).count()),}}struct 俾{丂:F,伟:G,久:侐,丢:C,亭:F,中:C,众:F,path:J<L>,丳:J<仼>,index:HashMap<伣,F,BuildHasherDefault<侎>>,}type
伣=[Q;3];fn 决(mut 亼:伣,一:F)->伣{亼[一/64]|=1<<(一%64);亼}impl 俾{fn 倥(&mut self,乜:&I,介:M<F>,侁:伣,丌:C,)->O{let l=self;let 丂=l.丂;let 仍=match 介{None=>乜.伹(丂),Some(一)=>G::丵(一),}&l.伟;let
仍=仍.不(乜.丙(丂));let mut 乆=[G::P;3];let 亁=F::from(乜.丸().亮());乆[..亁].copy_from_slice(&乜.佦(丂)[..亁]);for 一 in 仍.iter(){let 亁=F::from(乜.丸().亮());let Some(丈)=乆[..亁].iter().position(|乴|乴.test(一))else{continue;};let
七=丈 as K+1;let 亘=10*C::from(七);if 丌+亘>l.中{continue;}if l.众>=傻{return false;}l.众+=1;let mut 丄=乜.clone();let 丘=L::井{七,x:(一%Y)as K,y:(一/Y)as K,};if!丄.乔(丘){continue;}l.path.push(丘);let
丨=决(侁,一);l.兲(&丄,丨,丌+亘);let 儞=l.path.len()<l.亭&&丄.丝().is_none();let 儴=!儞||l.倥(&丄,Some(一),丨,丌+亘);l.path.pop();if!儴{return false;}}true}fn 兲(&mut self,丱:&I,丨:伣,丌:C){let
l=self;let 亽=1-l.丂;let 乮=倸(丱,亽);let 丕=l.久.丕-乮.丕;let 丅=l.久.丅-乮.丅;if 丕<=0&&丅<=0{return;}let 亖=l.久.亖-乮.亖;let 丢=丱.丢(l.丂)-l.丢;let 冷=丱.丝()==Some(习::于(l.丂));let
业=if 冷{C::MAX/2}else{3*丕+丅+10*亖+2*丢-丌};if let Some(&串)=l.index.get(&丨){if 丌>=l.丳[串].丌{return;}}let 丮=仼{丆:l.path.clone(),丌,丕,丅,亖,丢,业,};match l.index.get(&丨){Some(&串)=>l.丳[串]=丮,None=>{l.index.insert(丨,l.丳.len());l.丳.push(丮);}}}}fn
儗(j:&I,亭:F,中:C,丐:F)->J<仼>{主(j,亭,中,丐).0}fn 主(j:&I,亭:F,中:C,丐:F)->(J<仼>,F){if j.丝().is_some()||亭==0||丐==0{return(J::new(),0);}let 丂=j.丟();let 亽=1-丂;let mut
佄=俾{丂,伟:j.丙(亽)|j.丙(亽).且(),久:倸(j,亽),丢:j.丢(丂),亭,中,众:0,path:J::new(),丳:J::new(),index:HashMap::default(),};佄.倥(j,None,[0;3],0);let 众=佄.众;let mut 丳=佄.丳;丳.sort_by(|a,b|b.业.cmp(&a.业).then(a.丌.cmp(&b.丌)));丳.truncate(丐);(丳,众)}const
仂:C=1000000;const 侒:C=200;fn 偡(j:&I,q:F)->[C;5]{let 丁=j.丁(q);俈(j,q,侶(j,j.丅(q)&丁))}fn 俈(j:&I,q:F,乿:[C;3])->[C;5]{let 丁=j.丁(q);[j.三(q),3*j.丢(q),4*C::from(丁.count()),10*乿[0]+20*乿[1]+30*乿[2],10*C::from((j.书()&丁).count()),]}fn
侶(j:&I,丕:G)->[C;3]{[1,2,3].map(|七|C::from((丕&j.仐(七)).count()))}fn 偳(j:&I,丕:G)->C{let 乿=侶(j,丕);10*乿[0]+20*乿[1]+30*乿[2]}fn 偂(j:&I,q:F,乭:G)->C{let 丐=j.三(q)+j.丢(q)+侒;倰(j,q,倞(j,q,乭,U[1-q],丐),)}fn
偁(j:&I,q:F,乭:G)->(C,G){let 中=j.三(q)+j.丢(q);let(为,丌)=兰(j,q,乭,中,U[1-q],中+侒,);(倰(j,q,丌),为)}fn 倰(j:&I,q:F,丌:C)->C{if 丌==乳{return C::MIN;}j.三(q)+j.丢(q)-丌}fn
佺(仟:C)->C{仟.clamp(-侒,0)}fn 儩(j:&I,q:F,乭:[G;2],)->(C,[C;2]){let 丛=1-q;儨(j,q,||{[偂(j,q,乭[0]),偂(j,丛,乭[1]),]})}fn 兒(j:&I,q:F,世:F)->O{let 与=j.丙(q);let 三=j.三(q)+C::from(与.count())+4*C::from((与&j.丩()).count());let
丞=三.max(0)/10;let 亝=亝(世);if 丞+1>=亝.len()as C{return true;}let 丞=丞 as F;!(与&亝[丞]).is_empty()||!(j.丅(q)&亝[丞+1]).is_empty()}fn 儑(j:&I,q:F)->O{if q!=j.丟()||j.丝().is_some(){return
false;}let 世=U[1-q];let 三=j.三(q);let 丞=三.max(0)/10;let 亝=亝(世);if 丞+1<亝.len()as C{let 丞=丞 as F;if(j.丙(q)&亝[丞]).is_empty()&&(j.丅(q)&亝[丞+1]).is_empty(){return
false;}}借(j,q,true,世,三)!=乳}fn 亝(世:F)->&'static[G;2*Y-1]{static 偿:冹<[[G;2*Y-1];2]> =冹::new();let 仰=偿.get_or_init(||{let mut 万=[[G::P;2*Y-1];2];for(q,亝)in
万.iter_mut().enumerate(){let(儾,儿)=(U[q]%Y,U[q]/Y);for 一 in 0..T{let d=(一%Y).abs_diff(儾)+(一/Y).abs_diff(儿);for 億 in 亝.iter_mut().skip(d){億.丨(一);}}}万});&仰[F::from(世!=U[0])]}fn
儨(j:&I,q:F,亡:impl FnOnce()->[C;2],)->(C,[C;2]){let 代=[偡(j,q),偡(j,1-q)];倫(j,q,&代,亡)}fn 倫(j:&I,q:F,代:&[[C;5];2],亡:impl FnOnce()->[C;2],)->(C,[C;2]){let 丛=1-q;match
j.丝(){Some(习::于(佊))=>{return(if 佊==q{仂}else{-仂},[0,0])}Some(习::佑)=>return(0,[0,0]),None=>{}}let mut 业=代[0].iter().sum::<C>()-代[1].iter().sum::<C>();if
q==j.丟()&&兒(j,丛,U[q]){let mut 丄=j.clone();丄.佥();if 丄.丝().is_none()&&借(&丄,丛,true,U[q],丄.三(丛))!=乳{业-=仂/2;}}let 亡=亡();(业+佺(亡[0])-佺(亡[1]),亡)}
