// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type K=u8;type 住=u16;type Z=u32;type Q=u64;type 伤=u128;type 仁=i32;type C=i64;type 乺=f64;type O=bool;type 乨=String;type 也=Instant;type J<T>=Vec<T>;type
M<T>=Option<T>;use std::cell::RefCell as 仔;use std::cmp::Ordering::Equal as 俛;use std::cmp::Ordering::Greater as 俜;use std::cmp::Ordering::Less as 保;use
std::cmp::Reverse as 伥;use std::env::var as 净;use std::iter::once as 凁;use std::sync::OnceLock as 凂;use std::cell::{Cell,RefCell};use std::collections::{BTreeMap,HashMap};use
std::hash::BuildHasherDefault;use std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use
std::time::{Duration,Instant};const 傭:O=true;fn 元(j:&I,一:F,俕:C,丹:G,乓:C)->O{let 丂=j.丠();let 丶=1-丂;let 倾=傭&&乓<=j.三(丶)+2*j.丢(丶).max(0);let 伣=G::一(一)|G::一(一).且();if!倾&&(伣&丹).is_empty(){return
false;}let(x,y)=亙(一);let mut 丰=j.clone();if!丰.乒(L::亚{x,y}){return false;}if 俔(&丰,丂)<俕{return true;}倾&&佥(&丰,丶,false,U[丂])>乓}const 僘:K=2;const 僯:K=1;const
傜:K=2;const 傓:O=false;fn 偬(j:&I,丶:F)->[C;T]{儞(j,丶,乛(j,丶))}fn 倣(个:G,仱:&[C;T])->G{let 亇=个.iter().map(|一|仱[一]).max();let mut 丒=G::P;for 一 in 个.iter(){if Some(仱[一])==亇{丒.set(一);}}丒}fn
儥(j:&I,丂:F,兗:G,一:F)->O{let 伽=!j.丙(丂).test(一)&&!j.丙(1-丂).test(一);伽&&(G::一(一).且()&兗.不(j.丙(丂))).is_empty()}const 俴:F=4;const 侍:F=5;#[derive(Clone)]enum 乁{仿(L),他(J<L>),}impl
乁{fn 丆(&self)->&[L]{match self{乁::仿(丘)=>std::slice::from_ref(丘),乁::他(丆)=>丆,}}}fn 亙(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 儼(j:&I,万:&mut Vec<乁>){侯(j,万,Some((侍,俴)));}fn
侯(j:&I,万:&mut Vec<乁>,侻:M<(F,F)>){万.clear();if j.丞().is_some(){return;}let 丂=j.丠();let 亁=j.丷().亮();let mut 久=[G::P;4];let 伯=j.佨(丂);for 七 in 1..=亁{久[F::from(七)]=伯[F::from(七)-1];}for
专 in j.亣().iter(){let Some((並,七))=j.仪(专)else{continue;};let 丟=G::一(专).且()&久[F::from(七)];for 乞 in 丟.iter(){let(x,y)=亙(乞);万.push(乁::仿(L::产{並,x,y}));}}let
三=j.三(丂);let 丁=j.丁(丂);let 丮=j.似(丂);let 冨=match 僘{0=>丮,1=>{let 伮=j.map().丗.不(丁).且()&丁;丮.不(丁)|伮}_=>丮.不(丁),};for 七 in 1..=亁{let 丌=10*C::from(七);if 三<丌{break;}let
mut 丕=冨&久[F::from(七)];for 兙 in 1..七{丕=丕.不(久[F::from(兙)]);}let 冒=傓&&七==1&&j.丿()>=伩;for 一 in 丕.iter(){if 冒&&儥(j,丂,久[1],一){continue;}let(x,y)=亙(一);万.push(乁::仿(L::亓{七,x,y}));}}if
三>=亵{let 乂=j.丙(丂)&丮&j.仝();if j.丷().佝(){let mut 个=乂&j.map().个;if 个.count()>=2{个=倣(个,&偬(j,1-丂));}for 一 in 个.iter(){let(x,y)=亙(一);万.push(乁::仿(L::亶{x,y}));}}if
j.丷().伬(){let 伮=j.map().丗.不(j.丙(丂)).且();let 丕=(乂&伮).不(j.map().个);let 丹=丹(j,1-丂);let 俕=C::from((丹&j.丁(丂)).count());let 乓=佥(j,1-丂,false,U[丂]);let 乎={G::P};for
一 in 丕.iter().filter(|&一|{let 伣=G::一(一)|G::一(一).且();!(伣&乎).is_empty()||元(j,一,俕,丹,乓)}){let(x,y)=亙(一);万.push(乁::仿(L::亚{x,y}));}}}let 兂=match 僯{1=>亵,2=>10,_=>C::MAX,};if
三>=兂{let 丹=丹(j,1-丂);let 伽=j.map().丗.不(j.丙(丂)|j.丙(1-丂));for 专 in(j.亣()&丹).iter(){let Some((並,七))=j.仪(专)else{continue;};let 丟=G::一(专).且()&久[F::from(七)]&伽;let(侭,侮)=亙(专);let
伐={if j.map().个.test(专){continue;}L::亚{x:侭,y:侮}};for 乞 in 丟.iter(){let(x,y)=亙(乞);万.push(乁::他(vec![L::产{並,x,y},伐]));}}}if 三>=亵&&j.丷().伬(){儵(j,&久,万);}if
let Some((侷,丐))=侻{for 中 in 倦(j,侷,三,丐){if 中.丆.len()>1{万.push(乁::他(中.丆));}}}if let Some(乓)=侣(j,U[1-丂],三){if 乓.丆.len()>1{万.push(乁::他(乓.丆));}}}fn 儵(j:&I,久:&[G;4],万:&mut
Vec<乁>){let 丂=j.丠();let 丶=1-丂;let 丹=丹(j,丶);let 丣=j.丙(丂);let 丑=j.丙(丶);let 伮=丑.且();let 个=j.map().个;for 专 in(j.亣()&丹&j.丁(丂)).iter(){if 个.test(专){continue;}let
Some((並,七))=j.仪(专)else{continue;};let 儌=j.map().乕(专,U[丶]);let 丟=G::一(专).且()&久[F::from(七)];let(侭,侮)=亙(专);for 乞 in 丟.iter(){let 依=match 傜{1=>丣.test(乞)&&j.map().乕(乞,U[丶])>儌,2=>丣.test(乞)&&伮.test(乞),_=>丣.test(乞)||(丑.test(乞)&&乞!=U[丶]),};if!依{continue;}let(x,y)=亙(乞);万.push(乁::他(vec![L::产{並,x,y},L::亚{x:侭,y:
侮},]));}}}const 俿:F=1<<10;const 侘:F=40;type 傛=([Q;侘],J<份>);thread_local!{static 信:RefCell<J<M<傛>>> =RefCell::new(vec![None;俿]);}fn 倦(j:&I,亭:F,丬:C,丐:F)->J<份>{let(亽,hash)=亽(j,亭,丬,丐);let
乤=(hash as F)&(俿-1);let 介=信.with(|c|match&c.borrow()[乤]{Some((k,串))if*k==亽=>Some(串.clone()),_=>None,});if let Some(串)=介{return 串;}let 串=儡(j,亭,丬,丐);信.with(|c|c.borrow_mut()[乤]=Some((亽,串.clone())));串}fn
亽(j:&I,亭:F,丬:C,丐:F)->([Q;侘],Q){let 丂=j.丠();let 亾=1-丂;let 偰=j.丅(丂).不(j.丁(丂));let 亪=j.丅(亾)|偰;let mut k=[0u64;侘];let mut i=0;let mut 乣=|b:G|{k[i..i+3].copy_from_slice(&b.什());i+=3;};乣(j.丙(亾));乣(j.丁(亾));乣(j.丅(亾));for
七 in 1..=3u8{乣(j.仑(七)&亪);}乣(j.丨());乣(j.书());乣(j.丙(丂));乣(j.丁(丂));乣(偰);乣(j.map().丗);k[36]=j.三(丂)as Q;k[37]=j.丢(丂)as Q;k[38]=丬 as Q;let 丞=match j.丞(){None=>0,Some(习::佔)=>1,Some(习::亍(位))=>2+位
as Q,};k[39]=丂 as Q|(j.丷()as Q)<<2|丞<<8|(亭 as Q)<<16|(丐 as Q)<<32;let mut h:Q=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
伩:Z=8;const 俶:K=2;const 倂:C=6;fn 冠(j:&I,q:F,丣:G,丑:G)->C{let(丑,丣)=(C::from(丑.count()),C::from(丣.count()));{return 倂*(丑-丣)/4;}}const 傴:C=50;fn 児(j:&I,q:F,乛:&[G;2],价:&[G;2],)->C{let
亹=j.丠();let(侳,儆)=if 亹==q{(1,0)}else{(0,1)};let 偁=乛[侳]&价[儆];if 偁.is_empty(){return 0;}let 亖=1-亹;let 丬=j.三(亖)+j.丢(亖);let 仄=价[侳];let safe=偛(j,亖,乛[侳].不(偁),丬);let
众=C::from((仄.不(safe)&j.丁(亹)).count());let 偞=倂*(100-傴)*众/400;if 亹==q{偞}else{-偞}}fn 乛(j:&I,q:F)->G{侾(j,q,俶)}fn 侾(j:&I,q:F,专:K)->G{let mut 乛=G::P;if 专>3{return
乛;}for 七 in 专.max(1)..=3{乛|=j.仑(七);}乛&j.丅(q)&j.丁(q)}fn 丹(j:&I,丽:F)->G{let 丬=j.三(丽)+j.丢(丽);偛(j,丽,乛(j,丽),丬)}fn 了(j:&I,q:F)->G{丹(j,1-q)&j.丁(q)}fn 俔(j:&I,q:F)->C{C::from(了(j,q).count())}const
俵:C=3;fn 兞(丕:C)->C{丕/俵}const 僊:C=60;fn 丨(j:&I,q:F,了:G)->C{let 丁=j.丁(q);let 仄=j.丨()&丁;let safe=C::from(仄.不(了).count());let 乎=C::from((仄&了).count());let
丕=C::from(丁.count());let 倐=if j.丿()<=傘{丕/傗+傖}else{兞(丕)};倐*safe+倐*僊*乎/100}fn 偳(j:&I,q:F)->C{{return 0;}}const 傘:Z=15;const 傖:C=4;const 傗:C=俵;const 僩:C=2;const
僪:K=2;fn 偽(j:&I,q:F)->C{let 丁=j.丁(q);let 丶={j.丁(1-q)};let 丈=俌(丁,丶,q,倅);let 介=倄.with(|乻|{let 乤=&乻.borrow()[丈];(乤.0==丁&&乤.1==丶&&乤.2==q as K+1).then_some(乤.3)});if
let Some(下)=介{return 下;}let 下={冷(j,q,丁,丶)};倄.with(|乻|乻.borrow_mut()[丈]=(丁,丶,q as K+1,下));下}fn 俌(丁:G,丛:G,q:F,冎:F)->F{let[a,b,c]=丁.什();let[e,f,g]=丛.什();let
mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^q as Q).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;(hash
as F)&(冎-1)}fn 冷(j:&I,q:F,丁:G,丶:G)->C{let 丫=U[q];if!丁.test(丫){return 0;}let 中=佄(丁).不(G::一(丫));if 中.is_empty(){return 0;}let 丗=j.map().丗;let mut 丮=丶&丗;for
_ in 0..僪{丮=(丮|丮.且())&丗;}let 乶=中&丮;if 乶.is_empty(){return 0;}let 丈=俌(丁,乶,q,俰);let 介=俯.with(|乻|{let 乤=&乻.borrow()[丈];(乤.0==丁&&乤.1==乶&&乤.2==q as K+1).then_some(乤.3)});if
let Some(下)=介{return 下;}let 下=偾(丁,丫,乶);debug_assert_eq!(下,冸(丁,丫,丮));俯.with(|乻|乻.borrow_mut()[丈]=(丁,乶,q as K+1,下));下}const 倅:F=1<<15;const 俰:F=1<<12;thread_local!{static
倄:仔<J<(G,G,K,C)>> =仔::new(vec![(G::P,G::P,0,0);倅]);static 俯:仔<J<(G,G,K,C)>> =仔::new(vec![(G::P,G::P,0,0);俰]);}fn 佄(丁:G)->G{let n=丁.佇();let s=丁.佈();let
e=丁.俈();let w=丁.俉();let 兤=e.佇();let 內=w.佇();let 円=e.佈();let 军=w.佈();let 免=[n&兤&e,e&円&s,s&军&w,w&內&n];let 仓=|a:G,b:G|(a|b).不(a&b);let 倉=|[a,b,c,d]:[G;4]|{let(偣,倓)=(仓(a,b),a&b);let(偤,倕)=(仓(c,d),c&d);let
t=偣&偤;let 倔=仓(倓,倕);(仓(偣,偤),仓(倔,t),(倓&倕)|(t&倔))};let(兄,倹,充)=倉([n,e,s,w]);let(儫,倪,儬)=倉(免);let 倍=儫.不(兄);let 傃=仓(倹,倪);let 儢=仓(傃,倍);let 儍=倪.不(倹)|倍.不(傃);let
儣=仓(仓(充,儬),儍);丁&(儢|儣)}fn 冸(丁:G,丫:F,丮:G)->C{if!丁.test(丫){return 0;}let 丧=(佄(丁)&丮).不(G::一(丫));let 下=偾(丁,丫,丧);debug_assert_eq!(下,冹(丁,丫,丮));下}fn 偾(丁:G,丫:F,mut
丧:G)->C{if!丁.test(丫){return 0;}let 乘=丁.count();let mut 乶=0i64;let mut 亇=0i64;let mut 倈=|严:G|{let 中=C::from(乘-1-严.count());if 中>0{乶+=4;亇=亇.max(4*中);}};let
mut 丯=G::一(丫);while!丧.is_empty(){let 亀=(丯.且()&丁).不(丯);if 亀.is_empty(){for _ in 丧.iter(){倈(丯);}break;}for v in(亀&丧).iter(){let 之=丁.不(G::一(v));let mut 严=丯;loop{let
丄=(严|严.且())&之;if 丄==严{break;}严=丄;}倈(严);}丧=丧.不(亀);丯|=亀;}(乶+亇)/4}fn 冹(丁:G,丫:F,丮:G)->C{if!丁.test(丫){return 0;}let 乘=丁.count();let mut 乶=0i64;let mut 亇=0i64;for
v in(佄(丁)&丮).iter(){if v==丫{continue;}let 之=丁.不(G::一(v));let mut 严=G::一(丫);loop{let 丄=(严|严.且())&之;if 丄==严{break;}严=丄;}let 中=C::from(乘-1-严.count());if 中>0{乶+=4;亇=亇.max(4*中);}}(乶+亇)/4}fn
冊(j:&I,q:F)->C{僩*(偽(j,1-q)-偽(j,q))}const 傑:C=4;const 傐:C=0;const 傒:C=0;#[derive(Clone,Copy,PartialEq)]struct 亷{all:G,仐:G,任:G,}impl 亷{fn 代(j:&I,丽:F)->亷{{return
亷{all:G::P,仐:G::P,任:G::P,};}}fn 丌(&self,丕:G)->C{10*C::from((self.all&丕).count())+10*C::from((self.仐&丕).count())+10*C::from((self.任&丕).count())}}fn 倱(丁:G,丫:F,了:G,丅:亷)->C{if!丁.test(丫){return
0;}let 丧=(佄(丁)&了).不(G::一(丫));if 丧.is_empty(){return 0;}let 丈=俌(丁,丧|丅.all,丫.min(1),俣);let 介=俢.with(|乻|{let 乤=&乻.borrow()[丈];(乤.0==丁&&乤.1==丧&&乤.2==丅).then_some(乤.3)});if
let Some(下)=介{return 下;}let 下=兠(丁,丫,丧,丅);俢.with(|乻|乻.borrow_mut()[丈]=(丁,丧,丅,下));下}const 俣:F=1<<12;const 像:(G,G,亷,C)=(G::P,G::P,亷{all:G::P,仐:G::P,任:G::P,},-1,);thread_local!{static
俢:仔<J<(G,G,亷,C)>> =仔::new(vec![像;俣]);}fn 兠(丁:G,丫:F,mut 丧:G,丅:亷)->C{let 亗=|众:G|{傑*C::from(众.count())+4*傒*丅.丌(众)/100};let mut 亇=0i64;let mut 丯=G::一(丫);while!丧.is_empty(){let
亀=(丯.且()&丁).不(丯);if 亀.is_empty(){for v in 丧.iter(){亇=亇.max(亗(丁.不(丯|G::一(v))));}break;}for v in(亀&丧).iter(){let 之=丁.不(G::一(v));let mut 严=丯;loop{let 丄=(严|严.且())&之;if
丄==严{break;}严=丄;}亇=亇.max(亗(之.不(严)));}丧=丧.不(亀);丯|=亀;}亇}fn 償(j:&I,q:F,丣:G,丑:G)->C{let 乷=|丽:F|{if 丽==j.丠(){100}else{傐}};let 丶=1-q;let 亠=if 乷(q)==0{0}else{倱(j.丁(丶),U[丶],丑,亷::代(j,丶),)};let
兘=if 乷(丶)==0{0}else{倱(j.丁(q),U[q],丣,亷::代(j,q),)};(亠*乷(q)-兘*乷(丶))/400}const 債:C=25;fn 兏(j:&I,q:F,丣:G,丑:G)->C{let 亹=j.丠();let(丕,冲)=if 亹==q{(丑,1-q)}else{(丣,q)};let
亳=j.丅(冲)&丕;let 七=(1..=3u8).rev().find(|&七|!(亳&j.仑(七)).is_empty());let 下=七.map_or(0,|七|債*10*C::from(七)/100);if 亹==q{下}else{-下}}const 俾:C=0;const 僧:Z=12;fn
冬(丕:G,临:G)->G{let(n,s)=(临.佈(),临.佇());let(e,w)=(临.俈(),临.俉());丕&((n&(s|e|w))|(s&(e|w))|(e&w))}fn 儠(丁:G,丫:F,了:G)->G{if!丁.test(丫){return G::P;}let mut 万=G::P;for
v in(佄(丁)&了).不(G::一(丫)).iter(){let 之=丁.不(G::一(v));let mut 严=G::一(丫);loop{let 丄=(严|严.且())&之;if 丄==严{break;}严=丄;}万|=之.不(严);}万}fn 冁(j:&I,丽:F,了:G)->G{let 丁=j.丁(丽);let
俅=冬(丁,j.丙(1-丽));if 俅.is_empty(){return 俅;}俅.不(儠(丁,U[丽],了))}const 俽:C=0;fn 冃(j:&I,q:F,丣:G,丑:G)->C{if(俾==0&&俽==0)||j.丿()>僧{return 0;}let 亹=j.丠();let mut
乘=0;for(丽,佃)in[(1-亹,俾),(亹,俽)]{if 佃==0{continue;}let 了=if 丽==q{丣}else{丑};let 下=佃*C::from(冁(j,丽,了).count());乘+=if 丽==q{下}else{-下};}乘}fn 倧(j:&I,q:F)->C{if
j.三(q)+j.丢(q)>=0{return 0;}偺(j,j.丅(q)&j.丁(q))}const 傿:C=15;const 儂:[C;2]=[3,1];const 儀:[C;2]=[4,20];fn 佷(j:&I,q:F)->[C;3]{侹(j,j.丅(q)&j.丁(q))}#[cfg(any(test,feature="analysis"))]fn
凇(j:&I,q:F)->C{俐(佷(j,q))}fn 俐([_,偹,任]:[C;3])->C{let 倎=|七:F|(3-儂[七])*儀[七];-傿*偹+倎(0)*偹+倎(1)*任}const 催:C=0;const 傯:C=3;const 傮:C=100;fn 偭(仠:C)->C{if 仠<0{return
0;}催+傯*仠.min(傮)/2}const 侓:K=2;const 修:C=1;const 俭:C=3;const 傱:K=3;fn 亖(j:&I,q:F)->C{let 丗=j.map().丗;let mut 丅=G::P;for 七 in 1..=傱.min(3){丅|=j.仑(七);}let
丅=丅&j.丅(q)&j.丁(q);if 丅.is_empty(){return 0;}let mut 仒=丗.不(j.丙(q));let mut 亪=G::P;let mut 丟=0;for 乕 in 1..=俭{仒=(仒|仒.且())&丗;let 亼=(丅&仒).不(亪);丟+=(乕-1)*C::from(亼.count());亪|=亼;if
亪==丅{return 修*丟;}}丟+=俭*C::from(丅.不(亪).count());修*丟}const 僶:C=1;const 僳:Z=7;const 僲:C=2;const 僴:O=false;const 僵:C=0;fn 侀(j:&I,q:F)->C{冚(j,q,(僶,僳,僲,僴,僵),)}fn
冚(j:&I,q:F,(东,专,仆,伐,偓):(C,Z,C,O,C),)->C{if 东==0||j.丿()<专{return 0;}let 丗=j.map().丗;let mut 丅=j.丅(q)&j.丁(q)&j.仑(1);if 伐{let mut 丮=j.丅(1-q);for _ in 0..2{丮=(丮|丮.且())&丗;}丅=丅.不(丮);}if
丅==G::P{return 0;}let 偶=j.亅(q,1).不(j.丙(q));let 兿=j.丙(q)|偶;let mut 仒=偶;let mut 亪=G::P;let mut 丟=0;let mut 偔=0;for 乕 in 1..仆{仒=(仒|仒.且())&兿;let 亼=(丅&仒).不(亪);丟+=(乕-1)*C::from(亼.count());if
乕==1&&偓!=0&&q==j.丠(){偔=C::from((亼&j.亣()).count());}亪|=亼;if 亪==丅{break;}}丟+=(仆-1)*C::from(丅.不(亪).count());东*丟+偓*偔}fn 仉(j:&I,q:F)->C{{return 0;}}fn 値(j:&I,q:F)->C{{return
0;}}fn 偫(j:&I,q:F,了:G)->C{{return 0;}}const 傷:C=4;const 傸:C=4;#[cfg(any(test,feature="analysis"))]fn 伜(j:&I,q:F)->C{if j.丿()<伩{return 0;}偐(佷(j,q))}fn 偏(j:&I,乿:[C;3])->C{if
j.丿()<伩{return 0;}偐(乿)}fn 偐([六,_,_]:[C;3])->C{傸*(六-傷).max(0)}const 儃:C=8;fn 乡(j:&I,q:F)->(G,G){let 丁=j.丁(q);let 享=丁&j.丙(1-q).且();let 书=j.书()&丁;(享,享&(书|书.且()))}fn
偼(j:&I,q:F)->C{if(j.书()&j.丁(q)).is_empty(){return 0;}儃*C::from(乡(j,q).1 .count())}const 傢:C=4;const 傡:C=0;const 傣:Z=14;const 傠:C=2;fn 仼(j:&I,q:F)->C{{return
0;}}struct 俬{丗:G,乾:G,乪:G,}thread_local!{static 傤:仔<M<俬>> =const{仔::new(None)};}fn 儾(j:&I)->(G,G){傤.with(|一|{let mut 乧=一.borrow_mut();let 丗=j.map().丗;if
乧.as_ref().is_none_or(|z|z.丗!=丗){let 仹=仹(j);let mut 乾=G::P;for c in 丗.iter(){if 仹[c]<=傠{乾.set(c);}}*乧=Some(俬{丗,乾,乪:佴(j),});}乧.as_ref().map_or((G::P,G::P),|z|(z.乾,z.乪))})}fn
井(j:&I,q:F)->C{if j.丿()>傣{return 0;}let(乾,乪)=儾(j);let mut 乘=0;let 丵=|乴:G|C::from(乴.count());let(乀,丑)=(j.丁(q),j.丁(1-q));乘+=傢*(丵(乀&乾)-丵(丑&乾));乘+=傡*(丵(乀&乪)-丵(丑&乪));乘}fn
儹(j:&I,q:F)->C{{return 0;}}const 傺:C=20;const 傻:M<Z> =Some(45);const 傹:M<Z> =Some(30);fn 倵(j:&I,q:F)->C{let 任=j.丅(q)&j.丁(q)&j.仑(3);C::from((任&j.丁(1-q).且()).count())}fn
兑(j:&I,q:F)->C{let 乂=j.map().丗.不(j.丙(0)|j.丙(1)).count();let 乎=|儻:M<Z>|儻.is_some_and(|儋|乂<=儋);let mut 仵=0;if 乎(傻){仵+=倵(j,q);}if 乎(傹){仵-=倵(j,1-q);}傺*仵}const
伃:F=17;const 億:M<C> =Some(1000);const 倆:[C;伃]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const 俹:(Z,Z)=(5,15);const 俺:[C;伃]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const
僚:O={let mut i=0;let mut 倩=false;while i<伃{倩|=俺[i]!=倆[i];i+=1;}倩};fn 亘(侃:C,仭:C)->C{if 仭==100{侃}else{侃*仭/100}}fn 儯(j:&I,q:F)->C{let(亽,hash)=儰(j,q);let 乤=(hash
as F)&(俩-1);let 介=俨.with(|乻|{let 乻=乻.borrow();let(k,v)=&乻[乤];(*k==亽).then_some(*v)});if let Some(下)=介{return 下;}let 与=j.丿();let 乱=if 僚&&(俹.0..=俹.1).contains(&与){&俺}else{&倆};let
下=倮(j,q,乱);俨.with(|乻|乻.borrow_mut()[乤]=(亽,下));下}const 俩:F=1<<12;const 何:F=45;thread_local!{static 俨:仔<J<([Q;何],C)>> =仔::new(vec![([Q::MAX;何],0);俩]);}fn
儰(j:&I,q:F)->([Q;何],Q){let mut k=[0u64;何];let mut i=0;let mut 乣=|b:G|{k[i..i+3].copy_from_slice(&b.什());i+=3;};for s in 0..2{乣(j.丙(s));乣(j.丁(s));乣(j.丅(s));}for
七 in 1..=3u8{乣(j.仑(七));}乣(j.丨());乣(j.书());乣(j.亣());乣(j.map().丗);乣(j.map().个);k[39]=j.三(0)as Q;k[40]=j.三(1)as Q;k[41]=j.丢(0)as Q;k[42]=j.丢(1)as Q;k[43]=(q
as Q)|(j.丠()as Q)<<2|(j.丷()as Q)<<4|Q::from(j.丿())<<8;let 丞=match j.丞(){None=>0,Some(习::佔)=>1,Some(习::亍(位))=>2+位 as Q,};k[44]=丞;let mut h:Q=0;for&i in&傩{h=h.wrapping_add(k[i].wrapping_mul((2*i
as Q+1).wrapping_mul(0x9e3779b97f4a7c15)),);}h=(h^(h>>31)).wrapping_mul(0x517cc1b727220a95);(k,h^(h>>29))}const 傩:[F;29]=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,27,28,29,30,31,32,39,40,41,42,43,];#[inline(always)]fn
倮(j:&I,q:F,w:&[C;伃])->C{let 乛=[侾(j,q,侓),侾(j,1-q,侓),];let 侬=俶==侓;let mut 价=[G::P;2];let 乿=[佷(j,q),佷(j,1-q)];let 令=[俋(j,q,乿[0]),俋(j,1-q,乿[1]),];let(业,亢)=if
侬{倯(j,q,&令,||{let(丣,兯)=偆(j,q,乛[0]);let(丑,冞)=偆(j,1-q,乛[1]);价=[兯,冞];[丣,丑]})}else{儲(j,q,乛)};let 偮=偭(亢[0])-偭(亢[1]);if j.丞().is_some(){return 业+偮;}let 业=match
億{Some(佃)if 儛(j,j.丠())=>{let 业=if q==j.丠()&&业<=-仃/4{业+仃/2}else{业};if q==j.丠(){业+佃}else{业-佃}}_=>业,};let mut 业=业+亘(偮,w[6]);if w[..6].iter().any(|&x|x!=100){for(i,&仭)in
w.iter().enumerate().take(5){let 佺=令[0][i]-令[1][i];业+=亘(佺,仭)-佺;}let 偘=佻(亢[0])-佻(亢[1]);业+=亘(偘,w[5])-偘;}let(丣,丑)=if 侬{(价[1]&j.丁(q),价[0]&j.丁(1-q),)}else{(了(j,q),了(j,1-q))};业-侀(j,q)+侀(j,1-q)-仉(j,q)+仉(j,1-q)-値(j,q)+値(j,1-q)-偏(j,乿[0])+偏(j,乿[1])-偳(j,q)+偳(j,1-q)+偫(j,q,丣)-偫(j,1-q,丑)+亘(-2*倧(j,q)+2*倧(j,1-q),w[
7])+亘(冊(j,q),w[8])+亘(俐(乿[0])-俐(乿[1]),w[9],)+亘(-亖(j,q)+亖(j,1-q),w[10])+亘(冠(j,q,丣,丑)+if 侬{児(j,q,&乛,&价)}else{0},w[11],)+亘(丨(j,q,丣)-丨(j,1-q,丑),w[12],)+亘(偼(j,q)-偼(j,1-q),w[13])+亘(井(j,q),w[14])+亘(仼(j,q),w[15])+亘(儹(j,q),w[16])+兑(j,q)+償(j,q,丣,丑)+兏(j,q,丣,丑)+冃(j,q,丣,丑)}const
僉:Z=16;const 傳:K=0;const 備:K=0;const 傚:Z=20;const 僭:K=0;fn 倰(与:Z)->O{(伩..=傚).contains(&与)}fn 兊(与:Z)->O{(伩..=僉).contains(&与)}fn 冂(j:&I)->G{let 丂=j.丠();(j.丁(丂)&j.仝()&j.map().个).不(丹(j,1-丂))}fn
儝(j:&I)->M<F>{let 个=冂(j);if 个.is_empty(){return None;}let 仱=偬(j,1-j.丠());倣(个,&仱).iter().next()}fn 冓(j:&I)->(I,J<L>){let mut 丰=j.clone();let mut 丨=J::new();{return(丰,丨);}}fn
兌(j:&I)->(I,J<L>){let mut 丰=j.clone();let mut 丨=J::new();{return(丰,丨);}}fn 冇(j:&I)->(I,J<L>){{return(j.clone(),J::new());}}fn 佞(j:&I,丆:&[L])->M<I>{let
mut 丄=j.clone();丆.iter().all(|&c|丄.乒(c)).then_some(丄)}fn 冦(j:&I,上:&[L])->J<L>{let 丂=j.丠();let mut 上=上.to_vec();for i in 0..上.len(){if!matches!(上[i],L::亚{..}){continue;}let
mut 傁=上.clone();傁.remove(i);let(Some(傀),Some(傂))=(佞(j,&上),佞(j,&傁))else{continue;};if 俔(&傂,丂)>俔(&傀,丂)||佥(&傂,1-丂,false,U[丂])<佥(&傀,1-丂,false,U[丂]){continue;}let
Some(乐)=佞(j,&上[..i]).and_then(|丱|儝(&丱))else{continue;};let(x,y)=亙(乐);let mut 举=上.clone();举[i]=L::亶{x,y};if 佞(j,&举).is_some(){上=举;}}上}struct 價{凈:僿,丅:J<(Z,F,[K;傶])>,}const
佐:F=1;const 僟:F=2;const 俦:M<F> =None;const 傔:乺=2000.0;#[derive(Clone,Copy,PartialEq)]enum 二{伄,体,俫,}#[derive(Clone,Copy)]struct 佗{乷:Z,于:F,以:F,仴:二,乂:O,}const
僌:乺=1000.0;const 傟:伤=50;const 傾:乺=4000.0;const 傽:M<佗> =Some(佗{乷:100,于:2,以:2,仴:二::伄,乂:true,});const 僎:M<(C,F)> =Some((15,99));const 僇:F=12*佐;const 僞:F=3*佐;const
僀:F=56*佐;const 僫:M<C> =None;const 傏:F=F::MAX;const 僥:(F,F)=(7,8);const 僠:Q=300*佐 as Q;const 僝:F=2;const 僡:(F,F)=(侍+2,2*俴);const 僢:M<[C;伃]> =None;const
傎:乺=0.75;const 储:M<Z> =Some(6);const 傦:O=false;const 傥:C=10;const 傧:Z=6;#[derive(Clone,Copy)]struct 乙{九:M<也>,丸:M<也>,乔:M<也>,亐:Q,}#[derive(Default)]struct
余{丆:J<L>,伊:F,亞:Q,丝:F,两:F,候:F,人:F,业:M<C>,义:O,偱:O,佁:F,}#[derive(Clone)]struct 乽{丆:J<L>,伱:C,}struct 亨{丆:J<L>,両:I,first:M<Q>,丏:M<J<乽>>,}type 仾=HashMap<Q,C,BuildHasherDefault<侐>>;struct
企{丂:F,乊:O,丐:乙,亞:Q,休:仾,仦:M<J<乁>>,使:O,乖:M<伦>,伌:(F,F),亳:J<(F,C)>,佉:M<[C;伃]>,伹:Cell<F>,}const 僱:C=0;const 僛:C=25;const 傉:O=true;const 傈:O=false;const 傇:M<K>
=None;fn 亳(j:&I,丂:F)->J<(F,C)>{j.丅(1-丂).iter().filter_map(|一|{j.仪(一).map(|(_,七)|(一,10*C::from(七)))}).collect()}fn 兼(亳:&[(F,C)],両:&I,丂:F)->C{let(丣,丑)=(両.丙(丂),両.丁(1-丂));亳.iter().filter(|&&(一,_)|丣.test(一)||!丑.test(一)).map(|&(_,丌)|丌).sum()}fn
儒(j:&I,丝:&[乽],万:&mut Vec<乁>){let 以=丝.iter().map(|乗|乗.丆.as_slice());儓(j,以,(傉,傈,傇),万,);}fn 儓<'a>(j:&I,以:impl Iterator<Item=&'a[L]>,(书,且,七):(O,O,M<K>),万:&mut
Vec<乁>,){let 丂=j.丠();let 乀=j.丁(丂);let mut 伵=G::P;for 乗 in 以{for 丘 in 乗{if let L::亓{x,y,..}|L::产{x,y,..}=*丘{let 一=F::from(y)*Y+F::from(x);if 乀.test(一){伵|=G::一(一);}}}}if
伵.is_empty(){return;}let 乂=j.仝()&乀;let 三=j.三(丂);let 偙=|丘:L,万:&mut Vec<乁>|{if!万.iter().any(|a|a.丆()==[丘]){万.push(乁::仿(丘));}};if 书&&三>=亵&&j.丷().伬(){let mut
丕=伵;if 且{丕|=伵.且();}for 一 in(丕&乂).不(j.map().个).iter(){let(x,y)=亙(一);偙(L::亚{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.丷().亮()){if 三>=10*C::from(七){for 一
in(伵&乂).iter(){let(x,y)=亙(一);偙(L::亓{七,x,y},万);}}}}fn 侟(j:&mut I,丆:&[L])->O{丆.iter().all(|&丘|j.乒(丘))}fn 亡(丆:&[L])->Q{let mut hash:Q=0xcbf29ce484222325;for
丘 in 丆{let(亏,a,b,c)=match*丘{L::产{並,x,y}=>(1,Q::from(並),x,y),L::亓{七,x,y}=>(2,Q::from(七),x,y),L::亶{x,y}=>(3,0,x,y),L::亚{x,y}=>(4,0,x,y),};let 亦=亏|a<<8|Q::from(b)<<40|Q::from(c)<<48;hash=(hash^亦).wrapping_mul(0x0100000001b3);}hash}fn
供(両:&I,乗:&[L])->I{侄(&侜(両),乗)}fn 侜(両:&I)->I{let mut 丄=両.clone();丄.佧();丄}fn 侄(与:&I,乗:&[L])->I{let mut 丄=与.clone();for&丘 in 乗{丄.乒(丘);}丄.佧();丄}fn 仞(j:&I)->M<J<L>>{let
丂=j.丠();let 世=U[1-丂];let 伢=|举:&I|举.丞()==Some(习::亍(丂));for 一 in j.亣().iter(){if j.map().乕(一,世)!=1{continue;}let Some((並,_))=j.仪(一)else{continue;};let(x,y)=亙(世);let
丘=L::产{並,x,y};let mut 举=j.clone();if 举.乒(丘)&&伢(&举){return Some(vec![丘]);}}let 乓=侣(j,世,j.三(丂))?;let mut 举=j.clone();(侟(&mut 举,&乓.丆)&&伢(&举)).then_some(乓.丆)}fn
写(j:&I,q:F,买:C)->O{let 丌=倠(j,q,j.丅(q),U[1-q]);丌!=乳&&j.三(q)+买*j.丢(q)>=丌}fn 偲(j:&I)->O{let 丂=j.丠();{return false;}}impl 企{fn 們(&self,両:&I)->O{self.使&&両.丞()!=Some(习::亍(self.丂))&&!写(両,self.丂,僱)}fn
予(&self)->O{self.亞>=self.丐.亐||self.丐.九.is_some_and(|t|也::now()>=t)}fn 业(&mut self,両:&I,丝:&[乽],仚:C)->C{self.亞+=1;self.佅(両,丝,仚)}fn 佅(&self,両:&I,丝:&[乽],仚:C)->C{let
l=self;if 両.丞()==Some(习::亍(l.丂)){return 仃;}let 仈=l.仈(両);if 丝.is_empty(){return l.下(両).saturating_add(仈);}let 仚=仚.saturating_sub(仈);let mut 仮=C::MAX;let
与=侜(両);{let first=l.伹.get().min(丝.len()-1);let 乇=凁(first).chain((0..丝.len()).filter(move|&i|i!=first));for 丈 in 乇{仮=仮.min(l.下(&侄(&与,&丝[丈].丆)));if 仮<=仚{l.伹.set(丈);break;}}}仮.saturating_add(仈)}fn
仈(&self,両:&I)->C{if self.亳.is_empty(){return 0;}兼(&self.亳,両,self.丂)*僛/100}fn 下(&self,j:&I)->C{let l=self;let 伆=match&l.佉{Some(乱)=>倮(j,l.丂,乱),None=>儯(j,l.丂),};match&l.乖{Some(乖)if
j.丞().is_none()=>伆+乖.侃(j,l.丂),_=>伆,}}fn 佾(&self,丫:&I,么:&I)->M<價>{{None}}fn 倊(&self,乩:&mut Vec<乁>){if let Some(乖)=&self.乖{for 关 in&乖.佁{乩.push(乁::他(关.clone()));}}}#[allow(clippy::too_many_arguments)]fn
兲(&mut self,么:&I,伋:C,乩:&[乁],乇:&[(C,F)],乫:&mut[O],丝:&[乽],伎:&mut 仾,侶:O,)->(M<(F,I,C)>,O){let mut 丒=None;let mut 佟=伋;for&(佶,丈)in 乇{if 乫[丈]{continue;}if 侶&&佶!=C::MAX&&佶<=佟-伋{return(丒,true);}if
self.予(){return(丒,false);}乫[丈]=true;let 丆=乩[丈].丆();let mut 丄=么.clone();if!侟(&mut 丄,丆)||self.們(&丄){伎.insert(亡(丆),C::MIN/4);continue;}let 业=self.业(&丄,丝,佟);伎.insert(亡(丆),业-伋);if
业>佟{佟=业;丒=Some((丈,丄,业));}}(丒,false)}fn 伉(&mut self,丫:&I,丝:&[乽],仅:&[Q],儙:O)->亨{let l=self;let mut first=None;let mut 么=丫.clone();let mut 丆=J::new();let
mut 伋=l.业(&么,丝,C::MIN);let mut 伎=仾::default();let mut 乩=J::new();let mut 乇=J::new();let mut 丟=0usize;while 么.丞().is_none()&&!l.予(){if 丆.is_empty()&&儙{match&l.仦{Some(仦)=>乩.clone_from(仦),None=>{let
侻=if l.乊{僡}else{僥};侯(&么,&mut 乩,Some(侻));if let Some(乖)=l.乖.as_ref().filter(|g|g.兩){乩.push(乁::他(乖.上.clone()));}l.倊(&mut 乩);l.仦=Some(乩.clone());}}}else{if
丟<傏{儼(&么,&mut 乩);}else{侯(&么,&mut 乩,None);}l.倊(&mut 乩);}儒(&么,丝,&mut 乩);let 佾=l.佾(丫,&么);乇.clear();for(丈,亩)in 乩.iter().enumerate(){let k=亡(亩.丆());let 佶=伎.get(&k).or(l.休.get(&k)).copied();乇.push((佶.unwrap_or(C::MAX),丈));}let
mut 促=false;if!促{乇.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乫=vec![false;乩.len()];if 丆.is_empty(){for(丈,亩)in 乩.iter().enumerate(){乫[丈]=仅.contains(&亡(亩.丆()));}}let
mut 丒=None;for 侶 in[true,false]{let(串,再)=l.兲(&么,伋,&乩,&乇,&mut 乫,丝,&mut 伎,侶,);丒=串;if 丒.is_some()||!再{break;}}let Some((丈,丄,业))=丒 else{break;};if 丆.is_empty(){first=Some(亡(乩[丈].丆()));}丆.extend_from_slice(乩[丈].丆());么=丄;伋=业;丟+=1;}for(k,亠)in
伎{let 倻=l.休.entry(k).or_insert(亠);*倻=(*倻).max(亠);}亨{丆,両:么,first,丏:None,}}fn 以(&self,丄:&I)->J<J<L>>{let mut 万=J::new();if 丄.丞().is_some(){return 万;}let
乊=丄.丠();let 三=丄.三(乊);if let Some(乓)=侣(丄,U[self.丂],三){万.push(乓.丆);}for 中 in 倦(丄,侍+僟,三,僞){万.push(中.丆);}let mut 倶=J::new();兀(丄,&mut 倶);万.push(倶);let mut 丑=企{丂:乊,乊:true,丐:乙{亐:僠,..self.丐},亞:0,休:仾::default(),仦:None,使:false,乖:None,伌:(0,0),亳:J::new(),佉:None,伹:Cell::new(0),};let
上=丑.伉(丄,&[],&[],true);let mut 仅:J<Q> =上.first.into_iter().collect();万.push(上.丆);let mut 伊=1;while 伊<僝&&!仅.is_empty(){伊+=1;丑.亞=0;let 上=丑.伉(丄,&[],&仅,true);万.push(上.丆);let
Some(first)=上.first else{break};仅.push(first);}if let Some(乱)=僢{丑.亞=0;丑.佉=Some(乱);let 上=丑.伉(丄,&[],&[],true);万.push(上.丆);}万.retain(|丆|!丆.is_empty());万}fn
個(&self,両:&I)->J<乽>{let 与=侜(両);let 伆={self.下(&侄(&与,&[]))};self.以(&与).into_iter().map(|丆|{let 伱=self.下(&侄(&与,&丆))-伆;乽{丆,伱}}).collect()}fn 人(&mut self,丫:&I,亩:&乁,丝:&[乽])->M<亨>{let
mut 丰=丫.clone();if!侟(&mut 丰,亩.丆())||self.們(&丰){return None;}self.亞+=1;let 之=self.伉(&丰,丝,&[],false);let mut 丆=亩.丆().to_vec();丆.extend_from_slice(&之.丆);Some(亨{丆,両:之.両,first:Some(亡(亩.丆())),丏:None,})}fn
伶(&self,上:&亨,丝:&[乽])->C{let 业=self.佅(&上.両,丝,C::MIN);match&上.丏{Some(丏)if!丏.is_empty()=>业.min(self.佅(&上.両,丏,C::MIN)),_=>业,}}}impl 企{fn 儧(&mut self,两:&[亨],乏:&[M<C>],丝:&[乽],(乸,争):(M<F>,F),丐:乙,义:&mut
亄,)->M<F>{let 乸=乸?;let 内=|丈:F|乏[丈].unwrap_or(C::MIN);let mut 乇:J<F> =(0..两.len()).collect();乇.sort_by_key(|&丈|伥(内(丈)));let mut 于:J<F> =乇.into_iter().take(争).collect();if!于.contains(&乸){于.push(乸);}let
mut 京:J<J<I>> =J::new();for&丈 in&于{let 上=&两[丈];let mut 偯=J::new();if 上.両.丞().is_none(){let mut 丯:J<&[L]> =J::new();let 丏=上.丏.iter().flatten();for 乗 in
丝.iter().chain(丏){if!丯.contains(&乗.丆.as_slice()){丯.push(&乗.丆);偯.push(供(&上.両,&乗.丆));}}}京.push(偯);}let 乘:F=京.iter().map(J::len).sum();self.伌=(于.len(),乘);let
mut 丧=乘;let mut 丒:M<(C,O,F)> =None;for(乮,&丈)in 于.iter().enumerate(){let mut 乔=if 京[乮].is_empty(){self.伶(&两[丈],丝)}else{C::MAX};for 仴 in&京[乮]{let 下=self.兓(仴,丐,丧,义);丧-=1;乔=乔.min(下);}let
亡=(乔,丈==乸,伥(乮));let 価=丒.is_none_or(|(d,t,r)|亡>(d,t,伥(r)));if 価{丒=Some((乔,丈==乸,乮));}}丒.map(|(_,_,乮)|于[乮])}fn 兓(&self,j:&I,丐:乙,丧:F,义:&mut 亄,)->C{if j.丞().is_some(){return
self.下(j);}let 乷=丧.max(1);let 伖=match 丐.乔{Some(乔)=>{let 乭=也::now();let 仺=乔.saturating_duration_since(乭).div_f64(乷 as 乺);乙{九:Some(乭+仺.mul_f64(0.6)),丸:Some(乭+仺),乔:None,亐:Q::MAX,}}None=>乙{九:None,丸:None,乔:None,亐:(丐.亐/乷
as Q).max(1),},};let 丩=俓(j,伖,义,None,(None,None));丩.业.unwrap_or_else(||self.下(j))}}fn 入(乏:&[M<C>],俇:&[O],(乯,丈):(C,F),丮:C,mut 佳:impl FnMut(F)->C,)->M<F>{let
mut 伈=(佳(丈),丈);for(丛,业)in 乏.iter().enumerate(){let 佢=业.is_some_and(|业|业>=乯.saturating_sub(丮));if 丛==丈||!佢||!俇[丛]{continue;}let 下=佳(丛);if 下>伈.0{伈=(下,丛);}}(伈.1!=丈).then_some(伈.1)}fn
兕(丐:乙,乷:Z)->乙{let 乭=也::now();let 佺=乺::from(乷)/100.0;let 中=|t:也|乭+t.saturating_duration_since(乭).mul_f64(佺);乙{九:丐.九.map(中),丸:丐.丸.map(中),乔:None,亐:(伤::from(丐.亐)*伤::from(乷)/100).max(1)as
Q,}}impl 企{fn 兦(&self,两:&[亨],乏:&[M<C>],丝:&[乽],(乯,丈):(C,F),(丮,仮):(C,F),)->M<F>{let l=self;let 佳=|上:&亨|{if 上.両.丞()==Some(习::亍(l.丂)){return 仃;}let 仈=l.仈(&上.両);let
丏=上.丏.as_deref().unwrap_or(&[]);let mut 们:J<C> =丝.iter().chain(丏).map(|乗|l.下(&供(&上.両,&乗.丆))).collect();if 们.is_empty(){return l.下(&上.両).saturating_add(仈);}们.sort_unstable();们.truncate(仮.max(1));let
伟:C=们.iter().fold(0i64,|a,&v|a.saturating_add(v));(伟/们.len()as C).saturating_add(仈)};let 俇:J<O> =两.iter().map(|上|上.丏.is_some()).collect();入(乏,&俇,(乯,丈),丮,|i|佳(&两[i]))}fn
兖(&self,两:&[亨],乏:&[M<C>],丝:&[乽],(乸,乬):(M<F>,佗),(亻,义):(乙,&mut 亄),)->M<F>{let 乸=乸?;let 仠=Duration::from_secs_f64(傾/1e6*來().min(100.0),);let 亻=乙{丸:亻.丸.map(|丸|丸.checked_sub(仠).unwrap_or(丸)),..亻};let
亏=if 乬.仴==二::体{二::体}else{二::伄};let mut 乇:J<F> =(0..两.len()).filter(|&丈|丈!=乸&&乏[丈].is_some()).collect();乇.sort_by_key(|&丈|伥(乏[丈]));let 于:J<F> =凁(乸).chain(乇).take(乬.于.max(1)).collect();let
mut 京:J<J<I>> =J::new();for&丈 in&于{let 上=&两[丈];let mut 亿:J<(C,I)> =J::new();if 上.両.丞().is_none(){let mut 丯:J<&[L]> =J::new();let 丏=上.丏.iter().flatten();for
乗 in 丝.iter().chain(丏){if!丯.contains(&乗.丆.as_slice()){丯.push(&乗.丆);let 丰=供(&上.両,&乗.丆);亿.push((self.下(&丰),丰));}}}亿.sort_by_key(|(伱,_)|*伱);亿.truncate(乬.以.max(1));京.push(亿.into_iter().map(|(_,丰)|丰).collect());}let
乘:F=京.iter().map(J::len).sum();let 冫=if 乬.乂{伤::from(亻.亐)*傟/100}else{伤::from(亻.亐)*伤::from(100-乬.乷.min(100))/100};let 兝=Duration::from_secs_f64(僌/1e6*來().min(100.0),);let
儭=(冫/乘.max(1)as 伤).max(1)as Q;let mut 丧=乘;let mut 丒:M<(C,O,F)> =None;for(乮,&丈)in 于.iter().enumerate(){let mut 乔=if 京[乮].is_empty(){self.伶(&两[丈],丝)}else{C::MAX};let
倳=|丧:F|match 亻.丸{Some(丸)if 乬.乂=>{丸.saturating_duration_since(也::now()).div_f64(丧.max(1)as 乺)>=兝}_=>true,};let mut 亏=亏;let mut 倚=true;if 乬.乂&&亏==二::伄&&!京[乮].is_empty()&&!倳(丧){if
乬.仴==二::俫{亏=二::体;}else if 乮==0{return None;}else{丧-=京[乮].len();continue;}}for 仴 in&京[乮]{if 亻.丸.is_some_and(|丸|也::now()>=丸){return 丒.map(|(_,_,乮)|于[乮]);}if
亏==二::伄&&!倳(丧){倚=false;丧-=1;continue;}let mut 伖=乙{九:None,丸:None,乔:None,亐:儭,};if let Some(丸)=亻.丸{let 乭=也::now();let 仺=丸.saturating_duration_since(乭).div_f64(丧.max(1)as
乺);let 九=if 亏==二::伄{0.6}else{0.9};伖.九=Some(乭+仺.mul_f64(九));伖.丸=Some(乭+仺);伖.亐=Q::MAX;}let 下=self.兔(仴,亏,伖,义);丧-=1;乔=乔.min(下);}if!倚{if 乮==0{return None;}continue;}let
亡=(乔,丈==乸,伥(乮));let 価=丒.is_none_or(|(d,t,r)|亡>(d,t,伥(r)));if 価{丒=Some((乔,丈==乸,乮));}}丒.map(|(_,_,乮)|于[乮])}fn 兔(&self,j:&I,亏:二,丐:乙,义:&mut 亄)->C{if j.丞().is_some(){return
self.下(j);}match 亏{二::伄=>{let 丩=俓(j,丐,义,None,(None,None));丩.业.unwrap_or_else(||self.下(j))}二::体|二::俫=>{if 仞(j).is_some(){return 仃;}let mut 为=企{丂:self.丂,乊:false,丐,亞:0,休:仾::default(),仦:None,使:偲(j),乖:None,伌:(0,0),亳:J::new(),佉:None,伹:Cell::new(0),};let
上=为.伉(j,&[],&[],true);为.佅(&上.両,&[],C::MIN)}}}}fn 偂(两:&[亨],両:&I)->M<J<乽>>{两.iter().find(|p|p.丏.is_some()&&p.両.冄(両)).and_then(|p|p.丏.clone())}fn 养(串:&[乽],丝:&mut
Vec<乽>)->O{let 乄:J<_> =丝.iter().map(|r|r.丆.clone()).collect();for 乗 in 串{if 丝.iter().any(|r|r.丆==乗.丆){continue;}丝.push(乗.clone());}丝.sort_by_key(|乗|乗.伱);丝.truncate(僇);丝.iter().map(|r|&r.丆).ne(&乄)}fn
俒(j:&I,丐:乙,义:&mut 亄)->余{偷(j,丐,义,None)}fn 偷(j:&I,丐:乙,义:&mut 亄,乖:M<伦>,)->余{let 偿=兊(j.丿());let 予=(備!=0&&倰(j.丿())&&仞(j).is_none()).then(||冓(j)).filter(|(_,丨)|!丨.is_empty());let
乑=予.as_ref().map_or(j,|(丰,_)|丰);let 偦=(僭!=0&&倰(j.丿())&&仞(乑).is_none()).then(||冇(乑)).filter(|(_,丅)|!丅.is_empty());let 乑=偦.as_ref().map_or(乑,|(丰,_)|丰);let
倿=(偿&&傳!=0&&仞(乑).is_none()).then(||兌(乑)).filter(|(_,丨)|!丨.is_empty());let 伆=倿.as_ref().map_or(乑,|(丰,_)|丰);let mut 丩=俓(伆,丐,义,乖,(俦,傽));if let Some((_,丨))=倿{丩.丆.splice(0..0,丨);}if
let Some((_,丅))=偦{丩.丆.splice(0..0,丅);}if let Some((_,丨))=予{丩.丆.splice(0..0,丨);}if 偿&&false{丩.丆=冦(j,&丩.丆);}丩}fn 俓(j:&I,丐:乙,义:&mut 亄,乖:M<伦>,(乔,乬):(M<F>,M<佗>),)->余{let
丂=j.丠();let mut 丩=余::default();if j.丞().is_some(){return 丩;}if let Some(丆)=仞(j){丩.丆=丆;丩.业=Some(仃);return 丩;}let 丱=|乷:乺|match(丐.九,丐.丸){(Some(九),Some(丸))=>Some(九+(丸-九).mul_f64(乷)),_=>None,};if
储.is_some_and(|与|j.丿()>=与){义.両();}if 义.其(j){let 丆=义.与(j,丱(0.4));let 儖=丆.iter().any(|丘|{matches!(丘,L::亓{..}|L::亶{..}|L::亚{..})});let 亖=傦&&!儖&&j.丿()>=傧&&j.三(丂)>=傥;if!亖{丩.义=true;丩.丆=丆;return
丩;}义.両();}let 亻=丐;let 丐=乬.filter(|乬|!乬.乂).map_or(丐,|乬|兕(丐,乬.乷));let 丱=|乷:乺|match(丐.九,丐.丸){(Some(九),Some(丸))=>Some(九+(丸-九).mul_f64(乷)),_=>None,};let mut
为=企{丂,乊:false,丐:乙{九:丱(傎),..丐},亞:0,休:仾::default(),仦:None,使:偲(j),乖,伌:(0,0),亳:{亳(j,丂)},佉:None,伹:Cell::new(0),};let mut 丝=J::new();let mut 两:J<亨> =J::new();let
mut 仅=J::new();let mut 佩=false;let mut 人:J<乁> =J::new();let mut 克:M<C> =None;let mut 乑=为.乖.as_ref().filter(|g|g.乑).map(|g|乁::他(g.上.clone()));while 丩.伊<僀&&(两.is_empty()||!为.予()){let
俎=match 乑.take(){Some(亩)=>为.人(j,&亩,&丝),None=>None,};let 上=if let Some(上)=俎{上}else if 佩{let Some(亩)=人.pop()else{break;};match 为.人(j,&亩,&丝){Some(上)=>上,None=>continue,}}else{为.伉(j,&丝,&仅,true)};丩.伊+=1;let
俆=两.iter().any(|p|p.丆==上.丆);let first=上.first;let 俏=为.予();let mut 上=上;let mut 偋=false;let 况=match(僫,克){(Some(仠),Some(乯))=>{let 仚=乯.saturating_sub(仠);!俏&&!俆&&为.佅(&上.両,&丝,仚)<=仚}_=>false,};if!俏&&!俆&&!况{let
串=偂(&两,&上.両).unwrap_or_else(||为.個(&上.両));偋=养(&串,&mut 丝);上.丏=Some(串);}if!俆{两.push(上);}if 俏{break;}if!偋&&!佩{match first{Some(first)=>仅.push(first),None=>{佩=true;人=为.仦.clone().unwrap_or_default();人.retain(|a|!仅.contains(&亡(a.丆())));let
佾=为.佾(j,j);let 亠=|a:&乁|{为.休.get(&亡(a.丆())).copied().unwrap_or(C::MIN)};let mut 促=false;if!促{人.sort_by_key(亠);}}}}}let 儮=!为.予();丩.人=F::from(佩);丩.亞=为.亞;丩.丝=丝.len();丩.两=两.len();let
侵=||丐.丸.is_some_and(|t|也::now()>=t);let mut 乏:J<M<C>> =vec![None;两.len()];for 丈 in(0..两.len()).rev(){if 丈+1<两.len()&&侵(){break;}乏[丈]=Some(为.伶(&两[丈],&丝));}let
件=|乏:&[M<C>]|{let mut 丒:M<(C,F)> =None;for(丈,业)in 乏.iter().enumerate().rev(){if let Some(业)=*业{if 丒.is_none_or(|(乯,_)|业>乯){丒=Some((业,丈));}}}丒};let mut
丒=件(&乏);为.丐.九=丐.丸;while let Some((_,丈))=丒{if 两[丈].丏.is_some()||侵(){break;}let 串=偂(&两,&两[丈].両).unwrap_or_else(||为.個(&两[丈].両));两[丈].丏=Some(串);丩.候+=1;乏[丈]=Some(为.伶(&两[丈],&丝));丒=件(&乏);}if
let(Some((丮,仮)),Some((乯,丈)))=(僎,丒){if!侵(){if let Some(丛)=为.兦(&两,&乏,&丝,(乯,丈),(丮,仮)){丒=Some((乏[丛].unwrap_or(C::MIN),丛));}}}if let Some(乬)=乬.filter(|乬|!乬.乂||儮){let
乸=丒.map(|(_,丈)|丈);let 伈=为.兖(&两,&乏,&丝,(乸,乬),(亻,义));if let Some(丈)=伈{丒=Some((乏[丈].unwrap_or(C::MIN),丈));}}else if let Some(争)=乔{let 俎=也::now();for(丈,业)in
乏.iter_mut().enumerate(){业.get_or_insert_with(||为.伶(&两[丈],&丝));}丒=件(&乏);let 乸=丒.map(|(_,丈)|丈);let 侧=为.儧(&两,&乏,&丝,(乸,争),丐,义);if let Some(丈)=侧{丒=Some((乏[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.丿(),为.伌.0,为.伌.1,K::from(侧.is_some()&&侧!=乸),俎.elapsed
().as_secs_f64()*1000.0);}丩.业=丒.map(|(业,_)|业);if let Some((_,丈))=丒{丩.偱=为.乖.as_ref().is_some_and(|g|!g.上.is_empty()&&两[丈].丆.starts_with(&g.上));丩.佁=为.乖.as_ref().map_or(0,|g|{g.佁.iter().filter(|p|p.iter().all(|c|两[丈].丆.contains(c))).count()});let
mut 乜=j.clone();for&丘 in&两[丈].丆{if 乜.乒(丘){丩.丆.push(丘);}}}丩}fn 兵(丐:&dyn Fn(也,Z)->乙,mut 义:亄,侴:impl BufRead,佹:impl Write,)->Result<(),乨>{let mut 冀=俷::default();买(侴,佹,|伓,亥,与,乑|match
I::read(伓,亥,些::例,与){Ok(j)=>{let 亀=乖(&j,&mut 冀);let 丩=match 亀{Some(乖)=>{偷(&j,丐(乑,与),&mut 义,Some(乖))}None=>俒(&j,丐(乑,与),&mut 义),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",与,丩.伊,丩.亞,丩.丝,丩.候,丩.人,K::from(丩.偱),丩.佁,乑.elapsed());儈(&丩.丆)}Err(仳)=>{eprintln!("plan: cannot read the input: {}"
,仳);"WAIT".to_string()}},)}#[derive(Default)]struct 俷{准:BTreeMap<Z,F>,}struct 伦{上:J<L>,兩:O,乑:O,佁:J<J<L>>,全:J<(F,C,C)>,做:C,}impl 伦{fn 侃(&self,j:&I,q:F)->C{if
self.做==0{return 0;}let(乀,丑)=(j.丁(q),j.丁(1-q));let mut 乘=0;for&(一,下,伽)in&self.全{乘+=if 乀.test(一){下}else if 丑.test(一){-下}else{伽};}self.做*乘/4}}fn 乖(j:&I,丝:&mut
俷)->M<伦>{let 乭=j.丿();{return None;}}const 傶:F=8;enum 傌{凃,}struct 僿{q:F,d:[K;T],乶:G,伐:G,乾:傌,凅:O,三:C,}const 傊:乺=45.0;const 傞:乺=800.0;const 倁:乺=1.0;const
僬:乺=0.7;fn 丐(乑:也,与:Z)->乙{if let Some(亐)=净("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乙{九:None,丸:None,乔:None,亐,};}let
俒=if 与==1{倁.min(10.0)}else{倁};let 伞=(來()*俒).min(100.0);let 兣=if 与==1{傞}else{傊};let 丬=Duration::from_secs_f64(兣/1000.0*伞);let 乔=俦.map(|_|{let 伞=來().min(100.0);乑+Duration::from_secs_f64(傔/1000.0*伞)});乙{九:Some(乑+丬.mul_f64(僬)),丸:Some(乑+丬),乔,亐:Q::MAX,}}const
僖:F=8;const 僐:仗=仗{丕:2,丢:0,三:1,中:1,乶:2,佌:2,丹:4,仼:1,乪:0,侠:false,乇:僗,};const 僜:Z=0;const 僗:互=互::侏{仆:6};const 僕:K=K::MAX;const 僒:C=1;const 僻:仰=仰::俠;const 僓:C=16;const
僑:C=0;const 僔:F=32;fn 义()->亄{兮(僔)}fn 兮(争:F)->亄{let 亲=付::伂{买:僖,争,乃:僐,佼:僜,};let 主=僨.iter().map(|&乢|丳{佽:僕,仉:僒,佬:僓,作:僑,..乢}).collect();亄::丼(亲,主,丳::佚).冾(僻)}fn
main(){let 冕=io::stdin();let 冖=io::stdout();if let Err(仳)=兵(&丐,义(),冕.lock(),冖.lock()){eprintln!("plan: {}",仳);std::process::exit(1);}}const 僼:&str="CG_TIME_SCALE";fn
來()->乺{共(净(僼).ok().as_deref())}fn 共(下:M<&str>)->乺{下.and_then(|亥|亥.trim().parse::<乺>().ok()).filter(|伞|伞.is_finite()&&*伞>0.0).unwrap_or(1.0)}const _:()=assert!(傝==16);const
傝:F=16;const 傍:乺=0.4;const 僈:K=4;#[derive(Clone,Copy)]struct 伫{乪:G,倘:G,伺:G,}impl 伫{fn 代(j:&I)->伫{let(a,估)=偕(j,U[0]);let(b,佦)=偕(j,U[1]);let 乘=a[U[1]];let
侷=估[U[1]];let mut 乧=伫{乪:G::P,倘:G::P,伺:G::P,};for 一 in j.map().丗.iter(){if 估[一]==K::MAX||佦[一]==K::MAX{continue;}if 估[一].abs_diff(佦[一])<=1{乧.倘.set(一);}if
估[一].abs_diff(佦[一])<=僈{乧.伺.set(一);}let 兪=住::from(估[一])+住::from(佦[一])==住::from(侷);if 乘>0.0&&兪&&一!=U[0]&&一!=U[1]&&a[一]*b[一]/乘>=傍{乧.乪.set(一);}}乧}fn 佴(&self)->G{self.乪&self.伺}}fn
冘(j:&I,冑:G)->[K;T]{let 丗=j.map().丗;let mut 万=[K::MAX;T];let mut 交=冑&丗;let mut 亀=交;let mut 东=0u8;while!亀.is_empty(){for 一 in 亀.iter(){万[一]=东;}let 丄=(亀.且()&丗).不(交);交|=丄;亀=丄;东=东.saturating_add(1);}万}fn
偕(j:&I,专:F)->([乺;T],[K;T]){let 乚=冘(j,G::一(专));let mut 乇:J<F> =j.map().丗.iter().filter(|&c|乚[c]!=K::MAX).collect();乇.sort_by_key(|&c|乚[c]);let mut 丵=[0.0;T];丵[专]=1.0;for
一 in 乇{if 一==专{continue;}let 临=G::一(一).且()&j.map().丗;丵[一]=临.iter().filter(|&n|乚[n]!=K::MAX&&乚[n]+1==乚[一]).map(|n|丵[n]).sum();}(丵,乚)}const Y:F=12;const
T:F=Y*Y;const 事:F=4*Y;const 亸:Q=(1<<事)-1;const 佑:Q=1|1<<12|1<<24|1<<36;const 侌:Q=佑<<11;const 俼:Q=(1<<Y)-1;static 傅:[[Q;3];T]=儊();const fn 儊()->[[Q;3];T]{let
mut 側=[[0u64;3];T];let mut 一=0;while 一<T{let(x,y)=(一%Y,一/Y);let mut 丄=[F::MAX;4];if y>0{丄[0]=一-Y;}if y+1<Y{丄[1]=一+Y;}if x>0{丄[2]=一-1;}if x+1<Y{丄[3]=一+1;}let
mut i=0;while i<4{if 丄[i]!=F::MAX{側[一][丄[i]/事]|=1<<(丄[i]%事);}i+=1;}一+=1;}側}#[derive(Clone,Copy,Debug,PartialEq)]struct G([Q;3]);impl G{const P:G=G([0;3]);const
傄:G=G([亸;3]);#[inline]fn 一(一:F)->G{let mut 乴=G::P;乴.set(一);乴}#[inline]fn 临(一:F)->G{G(傅[一])}#[inline]fn test(self,一:F)->O{(self.0[一/事]>>(一%事))&1!=0}#[inline]fn
set(&mut self,一:F){self.0[一/事]|=1<<(一%事);}#[inline]fn clear(&mut self,一:F){self.0[一/事]&=!(1<<(一%事));}#[inline]fn is_empty(self)->O{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
什(self)->[Q;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 不(self,丛:G)->G{G([self.0[0]&!丛.0[0],self.0[1]&!丛.0[1],self.0[2]&!丛.0[2],])}#[inline]fn
iter(self)->侊{侊{侺:self.0,丱:0,}}#[inline]fn 佈(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俼)<<(事-Y)),(b>>Y)|((c&俼)<<(事-Y)),c>>Y,])}#[inline]fn 佇(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亸,((b<<Y)&亸)|(a>>(事-Y)),((c<<Y)&亸)|(b>>(事-Y)),])}#[inline]fn
俈(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侌&亸,(b>>1)&!侌&亸,(c>>1)&!侌&亸,])}#[inline]fn 俉(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佑&亸,(b<<1)&!佑&亸,(c<<1)&!佑&亸,])}#[inline]fn
且(self)->G{let l=self;l.佈()|l.佇()|l.俈()|l.俉()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丛:G)->G{G([self.0[0]&丛.0[0],self.0[1]&丛.0[1],self.0[2]&丛.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丛:G)->G{G([self.0[0]|丛.0[0],self.0[1]|丛.0[1],self.0[2]|丛.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丛:G){*self=*self|丛;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::傄.不(self)}}struct 侊{侺:[Q;3],丱:F,}impl Iterator for 侊{type Item=F;#[inline]fn
next(&mut self)->M<F>{let l=self;while l.丱<3{let 佲=l.侺[l.丱];if 佲!=0{l.侺[l.丱]=佲&(佲-1);return Some(l.丱*事+佲.trailing_zeros()as F);}l.丱+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{产{並:Z,x:K,y:K},亓{七:K,x:K,y:K},亶{x:K,y:K},亚{x:K,y:K},}impl L{fn 冤(&self)->乨{match*self{L::产{並,x,y}=>format!("MOVE {} {x} {y}",並),L::亓{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亶{x,y}=>format!("BUILD MINE {x} {y}"),L::亚{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
儈(丆:&[L])->乨{if 丆.is_empty(){return "WAIT".to_string();}let mut 乆=乨::with_capacity(16*丆.len());for(丈,丘)in 丆.iter().enumerate(){if 丈>0{乆.push(';');}乆.push_str(&丘.冤());}乆}#[derive(Clone,Copy,PartialEq,Default)]enum
些{佛,凄,儅,#[default]例,}impl 些{fn 亮(self)->K{match self{些::佛=>1,_=>3,}}fn 佝(self)->O{matches!(self,些::儅|些::例)}fn 伬(self)->O{self==些::例}}const 亜:K=K::MAX;struct
仂{乹:G,丗:G,个:G,乕:Box<[K]>,且:[[[K;4];T];2],}thread_local!{static 傼:RefCell<M<Arc<仂>>> =const{RefCell::new(None)};}impl 仂{fn 册(乹:G,个:G)->Arc<仂>{傼.with(|仌|{let
mut 仌=仌.borrow_mut();if let Some(优)=仌.as_ref(){if 优.乹==乹&&优.个==个{return Arc::clone(优);}}let 优=Arc::new(仂::你(乹,个));*仌=Some(Arc::clone(&优));优})}fn 你(乹:G,个:G)->仂{let
丗=!乹;const 僮:[[(仁,仁);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 且=[[[亜;4];T];2];for(q,丟)in 僮.iter().enumerate(){for 一 in
丗.iter(){let(x,y)=((一%Y)as 仁,(一/Y)as 仁);let mut 丵=0;for&(侨,侩)in 丟{let(伾,伿)=(x+侨,y+侩);if(0..Y as 仁).contains(&伾)&&(0..Y as 仁).contains(&伿){let 丄=伿 as F*Y+伾
as F;if 丗.test(丄){且[q][一][丵]=丄 as K;丵+=1;}}}}}let mut 乕=vec![亜;T*T].into_boxed_slice();let mut 係=[0u8;T];for 专 in 丗.iter(){let 仧=&mut 乕[专*T..(专+1)*T];仧[专]=0;係[0]=专
as K;let(mut 侰,mut 俑)=(0,1);while 侰<俑{let 一=係[侰]as F;侰+=1;for&丄 in&且[0][一]{if 丄!=亜&&仧[丄 as F]==亜{仧[丄 as F]=仧[一]+1;係[俑]=丄;俑+=1;}}}}仂{乹,丗,个,乕,且,}}#[inline]fn
乕(&self,专:F,乞:F)->K{self.乕[专*T+乞]}}const 僆:Z=100;const 亵:C=15;const 儁:[C;3]=[1,4,20];const U:[F;2]=[0,T-1];#[derive(Clone,Copy,PartialEq)]enum 习{亍(F),佔,}enum
亊{侖,侕(F),佘(F),}#[derive(Clone)]struct I{map:Arc<仂>,丷:些,丏:[G;2],丁:[G;2],乀:G,乥:G,丅:[G;2],七:[G;3],亯:G,仫:[Z;T],三:[C;2],丢:[C;2],丠:F,丿:Z,仢:Z,丞:M<习>,仡:O,伸:[O;2],}impl
I{fn 冄(&self,丛:&I)->O{let l=self;Arc::ptr_eq(&l.map,&丛.map)&&l.丷==丛.丷&&l.丏==丛.丏&&l.丁==丛.丁&&l.乀==丛.乀&&l.乥==丛.乥&&l.丅==丛.丅&&l.七==丛.七&&l.亯==丛.亯&&l.仫==丛.仫&&l.三==丛.三&&l.丢==丛.丢&&l.丠==丛.丠&&l.丿==丛.丿&&l.仢==丛.仢&&l.丞==丛.丞}}fn
允(mut 严:G,丏:G)->G{loop{let 丄=(严|严.且())&丏;if 丄==严{return 严;}严=丄;}}fn 兎(兒:G,一:F)->O{const 僤:[(仁,仁);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
仏=Y as 仁;let(x,y)=((一%Y)as 仁,(一/Y)as 仁);let mut 伷=[false;8];for(俀,&(侨,侩))in 伷.iter_mut().zip(僤.iter()){let(伾,伿)=(x+侨,y+侩);*俀=(0..仏).contains(&伾)&&(0..仏).contains(&伿)&&兒.test((伿*仏+伾)as
F);}let Some(乑)=伷.iter().position(|&俀|!俀)else{return true;};let mut 偢=0;let mut 丽=false;let mut 佮=false;for 东 in 1..=8{let 丱=(乑+东)%8;if 伷[丱]{if!佮{佮=true;丽=false;}丽|=丱%2==0;}else
if 佮{佮=false;偢+=F::from(丽);}}偢<=1}fn 倷(严:G,丏:G,一:F)->G{let 临=G::临(一);if!(临&严).is_empty()&&(临&丏).不(严).is_empty(){严|G::一(一)}else{允(严,丏)}}fn 亟(丏:G,伒:F)->G{if!丏.test(伒){return
G::P;}let mut 严=G::一(伒);loop{let 丄=(严|严.且())&丏;if 丄==严{return 严;}严=丄;}}impl I{fn 丠(&self)->F{self.丠}fn 丿(&self)->Z{self.丿}fn 丞(&self)->M<习>{self.丞}fn 丷(&self)->些{self.丷}fn
伙(&self,q:F)->C{let l=self;let 丅=l.丅[q];l.三[q]+10*C::from((丅&l.七[0]).count())+20*C::from((丅&l.七[1]).count())+30*C::from((丅&l.七[2]).count())}fn 三(&self,q:F)->C{self.三[q]}fn
丢(&self,q:F)->C{self.丢[q]}fn 俚(&self,q:F)->F{self.丅[q].count()as F}fn map(&self)->&仂{&self.map}fn 丙(&self,q:F)->G{self.丏[q]}fn 丁(&self,q:F)->G{self.丁[q]}fn
丅(&self,q:F)->G{self.丅[q]}fn 仪(&self,一:F)->M<(Z,K)>{let l=self;(l.丅[0]|l.丅[1]).test(一).then(||(l.仫[一],l.侸(一)))}fn 亣(&self)->G{self.丅[self.丠]&self.亯}fn
丨(&self)->G{self.乀}fn 书(&self)->G{self.乥}fn 冮(&self,一:F)->M<K>{(一<T&&(self.丅[0]|self.丅[1]).test(一)).then(||self.侸(一))}fn 仑(&self,七:K)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
冔(&mut self,q:F){let l=self;let 冴=l.仡;if l.仡{debug_assert_eq!(l.丁,[亟(l.丏[0],U[0]),亟(l.丏[1],U[1])]);}else{l.丁=[亟(l.丏[0],U[0]),亟(l.丏[1],U[1])];l.仡=true;}let
儤=l.丅[q].不(l.丁[q]);l.俄(儤);if!(冴&&l.伸==[true;2]){l.倜();}debug_assert_eq!(l.丢,[l.佯(0),l.佯(1)]);l.三[q]+=l.丢[q];if l.三[q]<0{l.三[q]=0;l.俄(l.丅[q]);l.伸[q]=false;}l.亯|=l.丅[q];}fn
倜(&mut self){for q in 0..2{self.倛(q);}}fn 倛(&mut self,q:F){self.丢[q]=self.佯(q);self.伸[q]=true;}fn 佯(&self,q:F)->C{let l=self;let 丁=l.丁[q];let 丅=丁&l.丅[q];let
mut 丢=C::from(丁.count())+4*C::from((丁&l.乀).count());for(七,冰)in 儁.iter().enumerate(){丢-=冰*C::from((丅&l.七[七]).count());}丢}fn 佧(&mut self){let l=self;if l.丞.is_some(){return;}if
l.丠==1{if l.丿>=僆{l.丞=Some(match l.伙(0).cmp(&l.伙(1)){俜=>习::亍(0),保=>习::亍(1),俛=>习::佔,});return;}l.丿+=1;}l.丠=1-l.丠;l.冔(l.丠);}fn 俁(&mut self,丆:&[L]){let l=self;if
l.丞.is_some(){return;}let 侫=l.仢;for&丘 in 丆{if l.優(丘,侫){continue;}l.乒(丘);if l.丞.is_some(){return;}}l.佧();}fn 優(&self,丘:L,侫:Z)->O{let l=self;match 丘{L::产{並,x,y}=>{l.伇(x,y).is_none()||並>=侫||l.倲(l.丠,並).is_none()}L::亓{七,x,y}=>{l.伇(x,y).is_none()||七==0||七>l.丷.亮()}L::亶{x,y}|L::亚{x,y}=>{l.伇(x,y).is_none()}}
}#[inline]fn 伇(&self,x:K,y:K)->M<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乹.test(y*Y+x)).then_some(y*Y+x)}fn 倲(&self,q:F,並:Z)->M<F>{self.丅[q].iter().find(|&一|self.仫[一]==並)}#[inline]fn
侸(&self,一:F)->K{if self.七[0].test(一){1}else if self.七[1].test(一){2}else{3}}fn 伭(&self,乊:F)->G{let 书=self.乥&self.丏[乊];let 丁=self.丁[乊];书|(丁&(丁&书).且())}fn
亅(&self,q:F,七:K)->G{let l=self;debug_assert!((1..=3).contains(&七));let 乊=1-q;let 丅=l.丅[0]|l.丅[1];let 伴=l.仝();let 冭=match 七{1 if l.丷==些::佛=>l.七[1]|l.七[2],1=>丅,2=>l.七[1]|l.七[2],_=>G::P,};let
亅=伴|l.丏[乊].不(冭);if 七<3{亅.不(l.伭(乊))}else{亅}}fn 佨(&self,q:F)->[G;3]{let l=self;let 乊=1-q;let 丅=l.丅[0]|l.丅[1];let 伴=l.仝();let 丑=l.丏[乊];let 仐=l.七[1]|l.七[2];let
冶=if l.丷==些::佛{仐}else{丅};let 伭=l.伭(乊);let 仄=[(伴|丑.不(冶)).不(伭),(伴|丑.不(仐)).不(伭),伴|丑,];debug_assert!((1..=3u8).all(|七|仄[F::from(七)-1]==l.亅(q,七)));仄}fn 佡(&self,q:F,七:K,一:F)->O{let
l=self;let 乊=1-q;let 债=l.丅[0].test(一)||l.丅[1].test(一);let 倖=if l.丏[乊].test(一){let 仐=l.七[1].test(一)||l.七[2].test(一);let 儐=match 七{1 if l.丷==些::佛=>!仐,1=>!债,2=>!仐,_=>true,};儐&&(七>=3||!l.儔(乊,一))}else{l.map.丗.test(一)&&!债&&!l.乀.test(一)&&!l.乥.test(一)&&一!=U[0]&&一!=U[1]};debug_assert_eq!(倖,l.亅(q,七).test(一));
倖}fn 儔(&self,乊:F,一:F)->O{let l=self;let 伐=|丱:F|l.乥.test(丱)&&l.丁[乊].test(丱);l.乥.test(一)||(l.丁[乊].test(一)&&l.map.且[0][一].iter().take_while(|&&丄|丄!=亜).any(|&丄|伐(F::from(丄))))}fn
偌(&self,q:F,一:F)->O{let 丁=self.丁[q];丁.test(一)||!(G::临(一)&丁).is_empty()}fn 似(&self,q:F)->G{self.丁[q]|self.丁[q].且()}fn 仝(&self)->G{let l=self;let 丅=l.丅[0]|l.丅[1];let
兆=G::一(U[0])|G::一(U[1]);l.map.丗.不(丅|l.乀|l.乥|兆)}fn 乒(&mut self,丘:L)->O{let l=self;if l.丞.is_some(){return false;}let q=l.丠;let 仜=match 丘{L::亓{七,x,y}=>l.冧(q,七,x,y),L::产{並,x,y}=>l.兡(q,並,x,y),L::亶{x,y}=>l.你(q,true,x,y),L::亚{x,y}=>l.你(q,false,x,y),};let
Some(仜)=仜 else{return false;};match 仜{亊::侖=>{}亊::侕(一)if l.仡=>{l.丁[q]=倷(l.丁[q],l.丏[q],一);}亊::佘(一)if l.仡=>{l.丁[q]=倷(l.丁[q],l.丏[q],一);let 丑=l.丁[1-q];l.丁[1-q]=if!丑.test(一){丑}else
if 一!=U[1-q]&&兎(丑,一){丑.不(G::一(一))}else{亟(l.丏[1-q],U[1-q])};}亊::侕(_)=>l.丁[q]=亟(l.丏[q],U[q]),亊::佘(_)=>{l.丁=[亟(l.丏[0],U[0]),亟(l.丏[1],U[1])];}}debug_assert!(!l.仡||l.丁==[亟(l.丏[0],U[0]),亟(l.丏[1],U[1])]);if
matches!(仜,亊::佘(_)){l.倜();}else{l.倛(q);}if!l.丏[0].test(U[0]){l.丞=Some(习::亍(1));}else if!l.丏[1].test(U[1]){l.丞=Some(习::亍(0));}true}fn 俄(&mut self,丕:G){let
l=self;l.丅[0]=l.丅[0].不(丕);l.丅[1]=l.丅[1].不(丕);for 七 in&mut l.七{*七=七.不(丕);}l.亯=l.亯.不(丕);}fn 偵(&mut self,q:F,一:F)->亊{let l=self;if(l.丅[0]|l.丅[1]).test(一){l.俄(G::一(一));}debug_assert!(!l.亯.test(一));l.乀.clear(一);l.乥.clear(一);let
乊=1-q;if l.丏[乊].test(一){l.丏[乊].clear(一);l.丏[q].set(一);亊::佘(一)}else if l.丏[q].test(一){亊::侖}else{l.丏[q].set(一);亊::侕(一)}}fn 冧(&mut self,q:F,七:K,x:K,y:K)->M<亊>{let
l=self;if 七==0||七>l.丷.亮(){return None;}let 一=l.伇(x,y)?;let 丌=10*C::from(七);if l.三[q]<丌||!l.偌(q,一)||!l.佡(q,七,一){return None;}let 仜=l.偵(q,一);l.偖(q,七,一,l.仢);l.仢=l.仢.saturating_add(1);l.三[q]-=丌;Some(仜)}fn
偖(&mut self,q:F,七:K,一:F,並:Z){self.丅[q].set(一);self.七[F::from(七)-1].set(一);self.仫[一]=並;}fn 兡(&mut self,q:F,並:Z,x:K,y:K)->M<亊>{let l=self;let 世=l.伇(x,y)?;let
专=l.倲(q,並)?;if!l.亯.test(专){return None;}let 七=l.侸(专);let 临=l.map.且[q][专];if 临.contains(&(世 as K))&&!l.佡(q,七,世){return None;}let mut 丒=l.map.乕(专,世);let
mut 伲=None;for&丄 in 临.iter().take_while(|&&丄|丄!=亜){let 丄=F::from(丄);let 乕=l.map.乕(丄,世);if 乕<丒&&l.佡(q,七,丄){丒=乕;伲=Some(丄);}}let 伲=伲?;let 仜=l.偵(q,伲);l.丅[q].clear(专);l.七[F::from(七)-1].clear(专);l.亯.clear(专);l.偖(q,七,伲,並);Some(仜)}fn
你(&mut self,q:F,乀:O,x:K,y:K)->M<亊>{let l=self;let 依=if 乀{l.丷.佝()}else{l.丷.伬()};let 一=l.伇(x,y)?;let 八=l.map.个.test(一);if!依||l.三[q]<亵||八!=乀||!l.丏[q].test(一)||!l.偌(q,一)||!l.仝().test(一){return
None;}if 乀{l.乀.set(一);}else{l.乥.set(一);}l.三[q]-=亵;Some(亊::侖)}}const 僂:C=1000000000;const 侑:C=0;const 僋:C=1;const 僽:C=2;impl I{fn read(伓:&str,与:&str,丷:些,丿:Z,)->Result<I,乨>{let
mut 个=J::new();let mut 乍=伓.lines();let 丵=侦(&mut 乍,"mine spot count")?;for _ in 0..丵{let[x,y]=仍(会(&mut 乍,"a mine spot")?,"a mine spot")?;个.push((佤(x)?,佤(y)?));}倬(乍,"the initial input")?;let
mut 乍=与.lines();let mut 侱=[0i64;4];for(下,乲)in 侱.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[便]=仍(会(&mut 乍,乲)?,乲)?;if 便.abs()>僂{return
Err(format!("{}: {} is out of range",乲,便));}*下=便;}let mut 乹=G::P;let mut 丕=[G::P;2];let mut 丁=[G::P;2];for y in 0..Y{let 仧=会(&mut 乍,"a map row")?.trim();if
仧.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,仧));}for(x,佊)in 仧.bytes().enumerate(){let 一=y*Y+x;match 佊{b'#'=>乹.set(一),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亃=F::from(佊==b'X'||佊==b'x');丕[亃].set(一);if 佊.is_ascii_uppercase(){丁[亃].set(一);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佊 as char))}}}}let
儕=侦(&mut 乍,"building count")?;let mut 五=J::new();for _ in 0..儕{let 仍=仍(会(&mut 乍,"a building")?,"a building")?;五.push(仍);}let 俚=侦(&mut 乍,"unit count")?;let
mut 丅=J::new();for _ in 0..俚{let 仍=仍(会(&mut 乍,"a unit")?,"a unit")?;丅.push(仍);}倬(乍,"the turn's input")?;let 偑=五.iter().find(|倒|倒[0]==0&&倒[1]==侑).ok_or("the bot's own HQ is not among the buildings")?;let
倽=侢(偑[2],偑[3],乹)?;let q=U.iter().position(|&伒|伒==倽).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倽))?;let mut 偩=G::P;for(x,y)in 个{if
乹.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}偩.set(y*Y+x);}let 侙=|亃:F|if 亃==0{q}else{1-q};let mut j=I{map:仂::册(乹,偩),丷,丏:[G::P;2],丁:[G::P;2],乀:G::P,乥:G::P,丅:[G::P;2],七:[G::P;3],亯:G::P,仫:[0;T],三:[0;2],丢:[0;2],丠:q,丿,仢:1,丞:None,仡:false,伸:[false;2],};for
亃 in 0..2{let 亱=侙(亃);j.丏[亱]=丕[亃];j.丁[亱]=丁[亃];j.三[亱]=侱[2*亃];j.丢[亱]=侱[2*亃+1];}let mut 偎=G::P;for[亱,亏,x,y]in 五{let 亃=偝(亱)?;let 一=侢(x,y,乹)?;if!丕[亃].test(一){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 偎.test(一){return Err(format!("two buildings at ({x}, {y})"));}偎.set(一);match 亏{侑
if 一==U[侙(亃)]=>{}侑=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}僋=>j.乀.set(一),僽=>j.乥.set(一),_=>return Err(format!("unknown building type {}",亏)),}}let
mut 丯=G::P;let mut 佱=0u32;for[亱,並,七,x,y]in 丅{let 亃=偝(亱)?;let 一=侢(x,y,乹)?;if!丕[亃].test(一){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
丯.test(一){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 並=Z::try_from(並).map_err(|_|format!("unit id {} is out of range",並))?;if
丯.iter().any(|丛|j.仫[丛]==並){return Err(format!("two units have id {}",並));}丯.set(一);j.丅[侙(亃)].set(一);j.七[七 as F-1].set(一);j.仫[一]=並;佱=佱.max(並);}if!丯.is_empty(){j.仢=佱.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佱))?;}j.亯=j.丅[q];j.仡=j.丁==[亟(j.丏[0],U[0]),亟(j.丏[1],U[1])];j.伸=[0,1].map
(|q|j.丢[q]==j.佯(q));Ok(j)}}fn 会<'a>(乍:&mut Lines<'a>,乲:&str)->Result<&'a str,乨>{乍.next().ok_or_else(||format!("the text ends before {}",乲))}fn 倬(mut 乍:Lines<'_>,乲:&str)->Result<(),乨>{match
乍.find(|乆|!乆.trim().is_empty()){Some(乆)=>Err(format!("extra text after the end of {}: {:?}",乲,乆)),None=>Ok(()),}}fn 仍<const N:F>(乆:&str,乲:&str)->Result<[C;N],乨>{let
mut 什=乆.split_whitespace();let mut 们=[0i64;N];for 下 in&mut 们{let 亦=什.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乲,乆))?;*下=亦.parse().map_err(|_|format!("{}: {:?} is not an integer",乲,亦))?;}if
什.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乲,乆));}Ok(们)}fn 侦(乍:&mut Lines<'_>,乲:&str)->Result<F,乨>{let[丵]=仍(会(乍,乲)?,乲)?;F::try_from(丵).ok().filter(|&丵|丵<=T).ok_or_else(||format!("{}: {} is out of range",乲,丵))}fn
佤(下:C)->Result<F,乨>{F::try_from(下).ok().filter(|&下|下<Y).ok_or_else(||format!("coordinate {} is off the map",下))}fn 侢(x:C,y:C,乹:G)->Result<F,乨>{let 一=佤(y)?*Y+佤(x)?;if
乹.test(一){return Err(format!("({x}, {y}) is a void cell"));}Ok(一)}fn 偝(亱:C)->Result<F,乨>{match 亱{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亱)),}}const
傫:C=15;const 働:C=6;const 倃:C=10;const 僦:K=3;const 僷:O=false;const 傰:C=0;const fn 佭(q:F)->F{if q==0{1}else{T-2}}const fn 俘(亂:O,一:F)->F{if 亂{T-1-一}else{一}}fn
冡(亂:O,丕:G)->J<F>{let mut 万:J<F> =丕.iter().collect();if 亂{万.reverse();}万}#[derive(Clone,Copy)]struct 丳{乎:C,佣:C,借:K,侲:C,佬:C,偈:C,佽:K,倞:C,倝:C,作:C,伏:C,传:C,乐:C,伔:C,仩:C,仉:C,侁:O,併:O,佭:C,}impl
丳{const fn 亂(&self,q:F)->O{if q==1{self.侁}else{self.併}}const 佚:丳=丳{乎:3,佣:2,借:12,侲:4,佬:傫,偈:働,佽:僦,倞:2,倝:2,作:0,伏:0,传:0,乐:0,伔:0,仩:0,仉:0,侁:僷,併:false,佭:傰,};const
fn 冽(self,伏:C,传:C,乐:C)->丳{丳{伏,传,乐,..self}}const fn 冼(self,伔:C,仩:C)->丳{丳{伔,仩,..self}}}fn 低(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 乵(j:&I,专:G)->[K;T]{let mut
乚=[K::MAX;T];let 丗=j.map().丗;let mut 乡=专&丗;let mut 丯=乡;let mut d=0u8;while!乡.is_empty(){for 一 in 乡.iter(){乚[一]=d;}let 丄=(乡.且()&丗).不(丯);丯|=丄;乡=丄;d=d.saturating_add(1);}乚}fn
儺(j:&I)->K{let 乚=乵(j,j.丙(0));j.丙(1).iter().map(|一|乚[一]).min().unwrap_or(K::MAX)}struct 仙<'a>{乢:&'a 丳,丂:F,丑:[K;T],伡:[K;T],乂:G,丽:G,丣:G,个:G,丅:G,}impl 仙<'_>{fn
丼<'a>(j:&I,乢:&'a 丳)->仙<'a>{let 丂=j.丠();let 乀=乵(j,j.丙(丂));let 丑=乵(j,j.丙(1-丂));let 伡=乵(j,G::一(U[1-丂]));let 乂=j.map().丗.不(j.丙(0)|j.丙(1));let mut 丽=G::P;for
一 in 乂.iter(){if 乀[一]<=丑[一]{丽.set(一);}}仙{乢,丂,丑,伡,乂,丽,丣:j.丙(丂),个:j.map().个,丅:j.丅(丂),}}fn 下(&self,一:F)->C{let l=self;let p=l.乢;let 乎=C::from((G::一(一).且()&l.乂).count());let
仆=p.借;let 佣=C::from(仆)-C::from(l.丑[一].min(仆));let 伒=if p.侲>0{C::from(l.伡[一].min(30))/p.侲}else{0};let 丏=C::from((G::一(一).且()&l.丣).count());let 乆=if 丏<=1{p.传}else{0};let
乐=if l.个.test(一){p.乐}else{0};let 乐=if 一==佭(l.丂)&&l.个.test(一){乐+p.佭}else{乐};let 侀=if 乎==0{p.伔}else{0};let 仩=p.仩*(22-C::from(l.伡[一].min(22)));let 仉=p.仉*C::from((G::一(一).且()&l.丅).count());p.乎*乎+p.佣*佣-伒+p.伏*丏-乆+乐-侀+仩-仉}fn
丒(&self,丕:G)->M<F>{let 农=self.乢.亂(self.丂);丕.iter().max_by_key(|&一|(self.下(一),伥(俘(农,一))))}fn 侥(&mut self,一:F){let l=self;l.乂.clear(一);l.丽.clear(一);l.丣.set(一);l.丅.set(一);}}fn
佂(j:&mut I,丘:L,万:&mut Vec<L>)->O{let 倇=j.乒(丘);if 倇{万.push(丘);}倇}fn 东(j:&mut I,专:F,乞:F,万:&mut Vec<L>)->O{let Some((並,_))=j.仪(专)else{return false;};let(x,y)=低(乞);佂(j,L::产{並,x,y},万)}fn
冯(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-倃}#[derive(Clone,Copy)]enum 乼{伨,仕{丨:K,丅:K},}fn 俙(j:&I,乢:&丳,仛:乼)->J<L>{let mut 乜=j.clone();let
mut 与=仙::丼(j,乢);let mut 万=J::new();亰(&mut 乜,&mut 与,&mut 万);match 仛{乼::伨=>典(&mut 乜,&mut 与,&mut 万),乼::仕{丨,丅}=>{儴(&mut 乜,&mut 与,丨,丅,&mut 万)}}万}fn 亰(j:&mut
I,与:&mut 仙<'_>,万:&mut Vec<L>){let 丂=与.丂;let mut 亖:J<F> =J::new();loop{let 久=j.亅(丂,1);let mut 件:M<(Z,F)> =None;for 专 in 冡(与.乢.亂(丂),j.亣()){if 亖.contains(&专){continue;}let
从=(G::一(专).且()&与.乂&久).count();if 从==0{亖.push(专);}else if 件.is_none_or(|(n,_)|从<n){件=Some((从,专));}}let Some((_,专))=件 else{break;};与.丅.clear(专);match 与.丒(G::一(专).且()&与.乂&久){Some(乞)if
东(j,专,乞,万)=>与.侥(乞),_=>{与.丅.set(专);亖.push(专);}}}for 专 in 亖{if!j.亣().test(专){continue;}let 世=[与.丽,与.乂].into_iter().find_map(|丕|{丕.iter().min_by_key(|&一|{(j.map().乕(专,一),俘(与.乢.亂(丂),一),)})});if
let Some(世)=世{东(j,专,世,万);}}}fn 典(j:&mut I,与:&mut 仙<'_>,万:&mut Vec<L>){let 丂=与.丂;let p=与.乢;let h=(p.佬-C::from(j.丿())).max(p.偈);let 冢=(C::from(儺(j))-p.倞).max(0)/p.倝.max(1)+p.作;loop{let
三=j.三(丂);let 丅=j.俚(丂)as C;let 仺=C::from(与.丽.count());let 一=与.丒(j.似(丂)&与.乂&j.亅(丂,1));let 偻=冯(h,(仺/(丅+1)).min(冢));let 倗=一.is_some()&&三>=倃&&偻>0;let 偉=4*h-亵;let
乐=偊(j,与);let 儚=乐.is_some()&&三>=亵&&偉>0;if 儚&&(!倗||偉>=偻){let(x,y)=低(乐.unwrap_or_default());if 佂(j,L::亶{x,y},万){continue;}break;}let Some(一)=一.filter(|_|倗)else{break;};let(x,y)=低(一);if!佂(j,L::亓{七:1,x,y},万){break;}与.侥(一);}}fn
偊(j:&I,与:&仙<'_>)->M<F>{let 丂=与.丂;(j.map().个&j.丁(丂)&j.仝()).iter().filter(|&乐|与.丑[乐]>与.乢.佽).min_by_key(|&乐|{(j.map().乕(U[丂],乐),俘(与.乢.亂(丂),乐),)})}fn 儴(j:&mut
I,与:&mut 仙<'_>,丨:K,丅:K,万:&mut Vec<L>,){let 丂=与.丂;for _ in 0..丨{let Some(乐)=偊(j,与)else{break;};let(x,y)=低(乐);if!佂(j,L::亶{x,y},万){break;}}for _ in 0..丅{let
Some(一)=与.丒(j.似(丂)&与.乂&j.亅(丂,1))else{break;};let(x,y)=低(一);if!佂(j,L::亓{七:1,x,y},万){break;}与.侥(一);}}fn 交(j:&I)->O{if j.丞().is_some(){return false;}let 丂=j.丠();let
三=j.三(丂);let 丹=伀::丼(j,丂,true);j.丙(1-丂).iter().any(|一|丹.丌[一]<=三)}#[derive(Clone,Copy)]struct 乌{乱:K,仛:乼,}const 俞:K=K::MAX;const 傋:[乼;8]=[乼::伨,乼::仕{丨:0,丅:0},乼::仕{丨:0,丅:1},乼::仕{丨:0,丅:2},乼::仕{丨:0,丅:俞,},乼::仕{丨:1,丅:0},乼::仕{丨:1,丅:1},乼::仕{丨:1,丅:俞,},];struct
俥<'a>{主:&'a[丳],伻:丳,之:乌,今:M<也>,冈:伪,}impl 俥<'_>{fn 乢(&self,东:乌)->&丳{&self.主[F::from(东.乱)%self.主.len()]}fn 丆(&self,j:&I,东:乌)->J<L>{俙(j,self.乢(东),东.仛)}}fn
俊(j:&I,丂:F)->Q{let mut hash:Q=0xcbf29ce484222325;let mut 侼=|亦:Q|hash=(hash^亦).wrapping_mul(0x0100000001b3);for(冝,乴)in[j.丙(丂),j.丅(丂),j.丨()].into_iter().enumerate(){for
一 in 乴.iter(){侼(((冝 as Q)<<8)|一 as Q);}侼(0xff);}侼(j.三(丂)as Q);hash}enum 付{伂{买:F,争:F,乃:仗,佼:Z,},}enum 仰{俸,俠,}struct 亄{亲:付,主:J<丳>,伻:丳,上:J<乌>,佪:J<Q>,伝:F,两:Z,佋:仰,伜:O,}impl
亄{fn 丼(亲:付,主:J<丳>,伻:丳)->亄{亄{亲,主,伻,上:J::new(),佪:J::new(),伝:0,两:0,佋:仰::俸,伜:false,}}fn 冾(mut self,佋:仰)->亄{self.佋=佋;self}fn 其(&mut self,j:&I)->O{let l=self;let
冏=matches!(l.亲,付::伂{..});let 具=!冏&&l.两>0&&l.伝>=l.佪.len();if!l.伜&&(具||交(j)){l.伜=true;}!l.伜}fn 両(&mut self){self.伜=true;}fn 与(&mut self,j:&I,今:M<也>)->J<L>{let
l=self;if l.两==0&&matches!(l.亲,付::伂{..}){let 丂=j.丠();let 儉=match l.佋{仰::俸=>false,仰::俠=>丂==1,};if 儉{let 亂=兟(j,丂);for 乢 in l.主.iter_mut(){if 丂==1{乢.侁=亂;}else{乢.併=亂;}}}}let
倥=俥{主:&l.主,伻:l.伻,之:乌{乱:0,仛:乼::伨,},今,冈:伪::傕,};let 丂=j.丠();let 公=l.佪.get(l.伝)==Some(&俊(j,丂));let 儳=matches!(l.亲,付::伂{佼,..}if 佼>0&&j.丿()>=佼);if!公||儳{let first=l.两==0;l.上=match
l.亲{付::伂{买,争,乃,..}=>{let 乃=&乃;let 之=僣;let mut 丟=上(j,&l.主,之,买,争,今,乃,);丟.resize(买,之);丟}};l.佪=match l.亲{付::伂{..}=>冐(j,&l.主,&l.上),};l.伝=0;l.两+=1;}let 东=l.上.get(l.伝).copied().unwrap_or(倥.之);l.伝+=1;倥.丆(j,东)}}fn
冐(j:&I,主:&[丳],上:&[乌])->J<Q>{let 丂=j.丠();let mut 偀=J::with_capacity(上.len());let mut 亴=j.clone();for&东 in 上{if 亴.丞().is_some(){break;}偀.push(俊(&亴,丂));亴=侚(&亴,&丆(&亴,主,东));}偀}const
僾:C=3;struct 伪{买:C,}impl 伪{const 傕:伪=伪{买:僾};}fn 丟(j:&I,专:G)->[K;T]{let 丗=j.map().丗;let mut 乚=[K::MAX;T];let mut 乡=专&丗;let mut 丯=乡;let mut d=0u8;while!乡.is_empty(){for
一 in 乡.iter(){乚[一]=d;}let 丄=(乡.且()&丗).不(丯);丯|=丄;乡=丄;d=d.saturating_add(1);}乚}fn 决(j:&I,q:F)->C{let 丣=丟(j,j.丁(q));let 丑=丟(j,j.丁(1-q));j.map().丗.iter().map(|一|match
丣[一].cmp(&丑[一]){_ if 丣[一]==K::MAX=>0,保=>2,俛=>1,俜=>0,}).sum()}const 僨:[丳;27]=主();const 僣:乌=乌{乱:16,仛:乼::伨,};const fn 主()->[丳;27]{let 伏=[0,2,4];let 传=[0,3,6];let
仩=[0,1,2];let mut 万=[丳::佚;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 伔=if g>0||t>0{4}else{0};万[i]=丳::佚.冽(伏[g],传[t],0).冼(伔,仩[w]);i+=1;}万}#[derive(Default)]struct
侗{丕:C,丢:C,三:C,乶:C,中:C,佌:C,丹:C,仼:C,}#[derive(Clone,Copy)]struct 仗{丕:C,丢:C,三:C,中:C,乶:C,佌:C,丹:C,仼:C,乪:C,侠:O,乇:互,}#[derive(Clone,Copy,PartialEq)]enum 互{俲,俤(侎),侏{仆:C},仯(仯),俟,}fn
冣(j:&I,q:F)->[K;T]{let 丣=乵(j,G::一(U[q]));let 丑=乵(j,G::一(U[1-q]));let mut 享=G::P;let mut 丽=G::P;for c in j.map().丗.iter(){if 丣[c]==K::MAX||丑[c]==K::MAX{continue;}if
丣[c]==丑[c]{享.set(c);}if 丣[c]<=丑[c]{丽.set(c);}}let d=乵(j,享);let mut 万=[K::MAX;T];for c in 丽.iter(){万[c]=d[c];}万}fn 儑(j:&I,q:F,享:&[K;T])->C{let d=乵(j,j.丁(q));(0..T).filter(|&c|享[c]!=K::MAX&&d[c]!=K::MAX).map(|c|match
d[c].cmp(&享[c]){保=>2,俛=>1,俜=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仯{僙,}impl 仯{fn 仭(self,a:C,b:C,d:C)->C{let 仸=(a-b).abs()/2;match self{仯::僙=>a.min(d/2),}}}fn
儷(j:&I,q:F,侪:仯)->[C;T]{let 丣=乵(j,G::一(U[q]));let 丑=乵(j,G::一(U[1-q]));let d=C::from(丣[U[1-q]]);let mut 万=[0;T];for c in 0..T{if 丣[c]!=K::MAX&&丑[c]!=K::MAX{万[c]=侪.仭(C::from(丣[c]),C::from(丑[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侎{僸(C),}impl 侎{fn 仭(self,仸:C)->C{match self{侎::僸(乯)=>(乯-仸).max(0).pow(2),}}}type 佖=[C;4];fn 冉(j:&I,q:F)->[C;T]{struct 俧{丁:G,伳:[住;T],仟:[住;T],仏:[C;T],中:[C;T],侅:住,}fn
侈(d:&mut 俧,v:F){d.侅+=1;d.伳[v]=d.侅;d.仟[v]=d.侅;d.仏[v]=1;for w in(G::一(v).且()&d.丁).iter(){if d.伳[w]==0{侈(d,w);d.仏[v]+=d.仏[w];d.仟[v]=d.仟[v].min(d.仟[w]);if
d.仟[w]>=d.伳[v]{d.中[v]+=d.仏[w];}}else{d.仟[v]=d.仟[v].min(d.伳[w]);}}}let mut d=俧{丁:j.丁(q),伳:[0;T],仟:[0;T],仏:[0;T],中:[0;T],侅:0,};let 丫=U[q];if d.丁.test(丫){侈(&mut
d,丫);}d.中[丫]=0;d.中}fn 冋(j:&I,q:F)->侗{let 丁=j.丁(q);let 中=冉(j,q);let 伡=乵(j,G::一(U[1-q]));let mut 万=侗{丕:C::from(丁.count()),丢:j.丢(q),三:j.三(q),丹:C::MAX,仼:决(j,q)/2,..侗::default()};for
一 in 丁.iter(){if 中[一]>0{万.乶+=1;万.中=万.中.max(中[一]);}if 一!=U[q]&&(G::一(一).且()&丁).count()<=1{万.佌+=1;}万.丹=万.丹.min(C::from(伡[一]));}万}fn 冱(j:&I,q:F,乃:&仗,伺:G)->C{let
伷=C::from((j.丙(q)&伺).count());let s=冋(j,q);let o=乃;o.丕*s.丕+o.丢*s.丢+o.三*s.三-o.中*s.中-o.乶*s.乶-o.佌*s.佌-o.丹*s.丹.min(30)+o.仼*s.仼+o.乪*伷}fn 佴(j:&I)->G{伫::代(j).佴()}fn
兜(j:&I)->G{let 丣=乵(j,G::一(U[0]));let 丑=乵(j,G::一(U[1]));let mut 乾=G::P;for c in j.map().丗.iter(){if 丣[c]!=K::MAX&&丑[c]!=K::MAX&&丣[c].abs_diff(丑[c])<=2{乾.set(c);}}乾}fn
仹(j:&I)->[C;T]{let a=乵(j,G::一(U[0]));let b=乵(j,G::一(U[1]));let mut 万=[C::MAX;T];for c in 0..T{if a[c]!=K::MAX&&b[c]!=K::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伅{乪:G,乾:G,乱:[C;T],仹:[C;T],乡:G,享:[K;T],}impl 伅{fn 代(j:&I,乃:&仗)->伅{let 偄=matches!(乃.乇,互::俲);let mut 乱=[0;T];if let 互::俤(儦)=乃.乇{for(w,仸)in 乱.iter_mut().zip(仹(j)){*w=if
仸==C::MAX{0}else{儦.仭(仸)};}}if let 互::仯(侪)=乃.乇{乱=儷(j,j.丠(),侪);}let(兾,乡)=match 乃.乇{互::侏{..}=>{let r=仹(j);let mut f=G::P;for(c,&仸)in r.iter().enumerate(){if
仸==0{f.set(c);}}(r,f)}_=>([C::MAX;T],G::P),};伅{乱,仹:兾,乡,享:if 乃.乇==互::俟{冣(j,j.丠())}else{[K::MAX;T]},乪:if 乃.乪!=0||偄{伫::代(j).佴()}else{G::P},乾:if 偄{兜(j)}else{G::P},}}}fn
伕(j:&I,q:F,乃:&仗,乧:伅)->佖{let 伟=冱(j,q,乃,乧.乪);match 乃.乇{互::俤(_)|互::仯(_)=>{let 丁=j.丁(q);let 冺:C=丁.iter().map(|c|乧.乱[c]).sum();[C::from(丁.count()),冺,伟,0]}互::侏{仆}=>{let
丁=j.丁(q);let d=乵(j,丁);let 儶:C=乧.乡.iter().map(|c|C::from(d[c]).min(仆)).sum();[C::from(丁.count()),-儶,伟,0]}互::俟=>[C::from(j.丁(q).count()),儑(j,q,&乧.享),伟,0,],互::俲=>{let
丙=j.丙(q);let 乪=C::from((丙&乧.乪).count());let 乾=C::from((丙&乧.乾).count());match 乃.乇{_=>[C::from(j.丁(q).count()),乪,乾,伟],}}}}fn 侚(j:&I,丆:&[L])->I{let mut 丄=j.clone();丄.俁(丆);if
丄.丞().is_none(){丄.俁(&[]);}丄}fn 丆(j:&I,主:&[丳],东:乌)->J<L>{俙(j,&主[F::from(东.乱)%主.len()],东.仛,)}fn 偗(j:&I,主:&[丳],上:&[乌],之:乌,买:F,)->I{let mut 亴=j.clone();for
与 in 0..买{if 亴.丞().is_some(){break;}let 东=上.get(与).copied().unwrap_or(之);亴=侚(&亴,&丆(&亴,主,东));}亴}fn 冗(j:&I,主:&[丳],侠:O)->J<(乌,J<L>)>{let mut 万:J<(乌,J<L>)>
=J::new();for 乱 in 0..主.len().min(F::from(K::MAX)){for&仛 in&傋{let 东=乌{乱:乱 as K,仛,};let c=丆(j,主,东);if!万.iter().any(|(_,丛)|*丛==c){万.push((东,c));}}}万}fn 儏(j:&I,主:&[丳],之:乌,买:F,争:F,今:M<也>,乃:&仗,)->J<乌>{let
丂=j.丠();let 佀=||今.is_some_and(|t|也::now()>=t);let 乧=伅::代(j,乃);let 亿=|上:&[乌]|伕(&偗(j,主,上,之,买),丂,乃,乧);let mut 丒:(佖,J<乌>)=(亿(&[]),J::new());let mut 乡:J<(I,J<乌>)>
=vec![(j.clone(),J::new())];for 儩 in 0..买{let mut 仇:J<(佖,I,J<乌>)> =J::new();let mut 丯:HashMap<Q,F> =HashMap::new();for(偍,上)in&乡{if 佀(){break;}for(东,c)in
冗(偍,主,乃.侠){let 丄=侚(偍,&c);let mut 侤=上.clone();侤.push(东);let v=伕(&丄,丂,乃,乧);let 伕=俊(&丄,丂);match 丯.get(&伕){Some(&丱)if 仇[丱].0>=v=>{}Some(&丱)=>仇[丱]=(v,丄,侤),None=>{丯.insert(伕,仇.len());仇.push((v,丄,侤));}}}}if
仇.is_empty(){break;}仇.sort_by(|a,b|b.0 .cmp(&a.0));仇.truncate(争);let 仌=儩+1==买||佀();for(i,(_,_,上))in 仇.iter().take(if 仌{争}else{1}).enumerate(){if i>0&&佀(){break;}let
v=亿(上);if v>丒.0{丒=(v,上.clone());}}if 仌{break;}乡=仇.into_iter().map(|(_,s,p)|(s,p)).collect();}丒.1}fn 上(j:&I,主:&[丳],之:乌,买:F,党:F,今:M<也>,乃:&仗,)->J<乌>{let 丂=j.丠();let
乧=伅::代(j,乃);let 亿=|上:&[乌]|伕(&偗(j,主,上,之,买),丂,乃,乧);let mut 丒:(佖,J<乌>)=(亿(&[]),J::new());let mut 争=2;loop{let 串=儏(j,主,之,买,争,今,乃);let v=亿(&串);if v>丒.0{丒=(v,串);}let
佀=今.is_some_and(|t|也::now()>=t);if 佀||(今.is_none()&&争>=党){break;}争*=2;}丒.1}const 僰:Z=7;fn 偒(q:F,亂:O)->丳{丳{佽:K::MAX,仉:2,佬:18,作:0,侁:亂&&q==1,併:亂&&q==0,..丳::佚}}fn
偡(j:&I,丂:F,亂:O)->C{let mut j=j.clone();let 乀=偒(丂,亂);let 丑=偒(1-丂,false);loop{if j.丞().is_some()||j.丿()>=僰||交(&j){break;}let 乢=if j.丠()==丂{&乀}else{&丑};let
丆=俙(&j,乢,乼::伨);j.俁(&丆);}let 丣=乵(&j,j.丁(丂));let 丛=乵(&j,j.丁(1-丂));let mut 仵=0;for c in j.map().丗.iter(){match 丣[c].cmp(&丛[c]){保=>仵+=1,俜=>仵-=1,俛=>{}}}仵}fn
兟(j:&I,丂:F)->O{偡(j,丂,true)>=偡(j,丂,false)}const 傪:F=4+12;fn 买(侴:impl BufRead,mut 佹:impl Write,mut 侞:impl FnMut(&str,&str,Z,也)->乨,)->Result<(),乨>{let mut
乍=俳{停:侴};let Some(first)=乍.乆()?else{return Ok(());};let mut 伓=format!("{first}\n");乍.take(丵(&first,"mine spot count")?,&mut 伓)?;let mut 与=0;loop{let Some(first)=乍.乆()?else{return
Ok(());};let 乑=也::now();与+=1;let mut 亥=format!("{first}\n");乍.take(傪-1,&mut 亥)?;for 乲 in["building count","unit count"]{let 乆=乍.偟()?;let n=丵(&乆,乲)?;亥.push_str(&乆);亥.push('\n');乍.take(n,&mut
亥)?;}let 侞=侞(&伓,&亥,与,乑);writeln!(佹,"{}",侞).and_then(|()|佹.flush()).map_err(|仳|format!("turn {}: cannot write the answer: {}",与,仳))?;}}struct 俳<R>{停:R,}impl<R:BufRead>俳<R>{fn
乆(&mut self)->Result<M<乨>,乨>{let mut 乆=乨::new();match self.停.read_line(&mut 乆){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(乆.trim_end_matches(['\r','\n']).to_string())),Err(仳)=>Err(format!("cannot read input: {}",仳)),}}fn
偟(&mut self)->Result<乨,乨>{self.乆()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亥:&mut String)->Result<(),乨>{for
_ in 0..n{亥.push_str(&self.偟()?);亥.push('\n');}Ok(())}}fn 丵(乆:&str,乲:&str)->Result<F,乨>{match 乆.trim().parse::<F>(){Ok(n)if n<=僁=>Ok(n),_=>Err(format!("bad {} {:?}",乲,乆)),}}const
僁:F=144;const 僺:C=3;const 傲:C=2;const 僅:F=16;fn 兴(j:&I,万:&mut Vec<L>){let q=j.丠();let mut 亲=俻{s:j.clone(),q,丶:1-q,世:U[1-q],佫:U[q],与:j.丿(),万,};亲.但();}struct
俻<'a>{s:I,q:F,丶:F,世:F,佫:F,与:Z,万:&'a mut Vec<L>,}fn 侉(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 侽(並:Z,一:F)->L{let(x,y)=侉(一);L::产{並,x,y}}fn 偸(七:K,一:F)->L{let(x,y)=侉(一);L::亓{七,x,y}}impl
俻<'_>{fn 但(&mut self){let l=self;if l.仞(){return;}l.亰();if l.仞(){return;}l.五();l.冩();}fn 乚(&self,专:F,乞:F)->C{C::from(self.s.map().乕(专,乞))}fn 乒(&mut self,丘:L)->O{let
乫=self.s.乒(丘);if 乫{self.万.push(丘);}乫}fn 伢(&self,举:&I)->O{举.丞()==Some(习::亍(self.q))}fn 仞(&mut self)->O{let l=self;if l.s.丞().is_some(){return false;}for
一 in l.s.亣().iter(){if l.乚(一,l.世)!=1{continue;}let Some((並,_))=l.s.仪(一)else{continue;};let 丘=侽(並,l.世);let mut 举=l.s.clone();if 举.乒(丘)&&l.伢(&举){return l.乒(丘);}}let
Some(乓)=l.儜()else{return false;};let mut 举=l.s.clone();if!乓.iter().all(|&丘|举.乒(丘))||!l.伢(&举){return false;}for 丘 in 乓{l.乒(丘);}true}fn 儜(&self)->M<J<L>>{if
self.兰(){debug_assert!(self.健().is_none());return None;}self.健()}fn 兰(&self)->O{let l=self;let 三=l.s.三(l.q);let mut 丮=l.s.丁(l.q);let mut 丟=0;while!丮.test(l.世){丟+=1;let
倸=丮|丮.且();if 10*丟>三||倸==丮{return true;}丮=倸;}false}fn 健(&self)->M<J<L>>{let l=self;const 俪:C=C::MAX;let 亁=l.s.丷().亮();let 久:J<G> =(1..=亁).map(|七|l.s.亅(l.q,七)).collect();let
仲=|一:F|{久.iter().position(|乴|乴.test(一)).map(|丈|(丈 as K+1,10*(丈 as C+1)))};let 丁=l.s.丁(l.q);let mut 丌=[俪;T];let mut 乄=[F::MAX;T];let mut 乫=[false;T];for
一 in 丁.iter(){丌[一]=0;}loop{let mut 丄:M<F> =None;for 一 in 0..T{if!乫[一]&&丌[一]<俪&&丄.is_none_or(|n|丌[一]<丌[n]){丄=Some(一);}}let Some(一)=丄 else{break;};if 丌[一]>l.s.三(l.q){break;}乫[一]=true;if
一==l.世{break;}for&临 in&l.s.map().且[0][一]{if 临==亜{break;}let 临=F::from(临);if 乫[临]||丁.test(临){continue;}let Some((_,亗))=仲(临)else{continue;};if 丌[一]+亗<丌[临]{丌[临]=丌[一]+亗;乄[临]=一;}}}if
丌[l.世]>l.s.三(l.q){return None;}let mut 乓=J::new();let mut 一=l.世;while!丁.test(一){let(七,_)=仲(一)?;乓.push(偸(七,一));一=乄[一];}乓.reverse();Some(乓)}fn 亠(&self,丰:&I)->C{let(丂,仨)=(self.q,self.丶);let
乄=&self.s;let 丵=|乴:G|C::from(乴.count());let 丏=丵(丰.丙(丂))-丵(乄.丙(丂));let 侂=丵(乄.丙(仨))-丵(丰.丙(仨));let 众=丵(乄.丁(仨))-丵(丰.丁(仨));let 佰=乄.伙(仨)-丰.伙(仨);let 丨=丵(乄.丨()&乄.丙(仨))-丵(丰.丨()&丰.丙(仨));12*丏+20*侂+8*(众-侂).max(0)+5*佰+25*丨}fn
偪(&self,一:F)->C{let l=self;let 乐=l.s.map().个.test(一);if 乐&&l.s.丷().佝()&&!l.s.丙(l.q).test(一){20}else{0}}fn 倭(&self,丐:C)->O{let l=self;l.s.丅(l.丶).iter().any(|一|l.乚(一,l.佫)<=丐)}fn
亰(&mut self){let l=self;let mut 丅:J<(C,F)> =l.s.亣().iter().map(|一|(l.乚(一,l.世),一)).collect();丅.sort_unstable();for(亼,一)in 丅{if l.s.丞().is_some(){return;}let
Some((並,七))=l.s.仪(一)else{continue;};let 久=l.s.亅(l.q,七);let 临=l.s.map().且[l.q][一];let mut 丒:M<(C,F)> =None;for&丄 in 临.iter().take_while(|&&丄|丄!=亜){let 丄=F::from(丄);if!久.test(丄){continue;}let
mut 举=l.s.clone();if!举.乒(侽(並,丄)){continue;}let 下=if l.伢(&举){100000}else{l.亠(&举)+10*(亼-l.乚(丄,l.世))+l.偪(丄)};if 丒.is_none_or(|(乯,_)|下>乯){丒=Some((下,丄));}}if
let Some((下,丄))=丒{if 下>0{l.乒(侽(並,丄));}}}}fn 五(&mut self){let l=self;if l.s.丞().is_some(){return;}if l.倭(僺){l.冥();}else{l.丨();}}fn 冥(&mut self){let l=self;if!l.s.丷().伬()||l.s.三(l.q)<亵{return;}let
临=l.s.map().且[l.q][l.佫];let 丕:J<F> =临.iter().take_while(|&&一|一!=亜).map(|&一|F::from(一)).collect();let 乀=l.s.丙(l.q);if 丕.iter().any(|&一|乀.test(一)&&l.s.书().test(一)){return;}for
一 in 丕{let(x,y)=侉(一);if l.乒(L::亚{x,y}){return;}}}fn 丨(&mut self){let l=self;if!l.s.丷().佝(){return;}while l.s.三(l.q)>=亵{let 乂=l.s.map().个&l.s.丙(l.q)&l.s.丁(l.q)&l.s.仝();let
Some(一)=乂.iter().min_by_key(|&一|(l.乚(一,l.佫),一))else{return;};let(x,y)=侉(一);if!l.乒(L::亶{x,y}){return;}}}fn 冩(&mut self){let l=self;let 偠=if l.与<=3{0}else{5};for
_ in 0..僅{if l.s.丞().is_some(){return;}let 三=l.s.三(l.q);if 三<10{return;}let 光=l.倭(傲);let 丮=l.s.似(l.q);let mut 丒:M<(C,L)> =None;let mut 俍:M<(C,L)> =None;let
mut 倏=G::P;for 七 in 1..=l.s.丷().亮(){let 久=l.s.亅(l.q,七);let 从=(丮&久).不(倏);倏=久;let 亗=10*C::from(七);if 亗>三{continue;}for 一 in 从.iter(){let 丘=偸(七,一);let mut
举=l.s.clone();if!举.乒(丘){continue;}let 丧=举.三(l.q);let 丢=举.丢(l.q);let 佰=l.s.伙(l.丶)-举.伙(l.丶);let 儇=if 佰>0&&光{丧+丢>=0}else{丢>=0&&(丧>=偠||佰>0)};if!儇{continue;}let
亠=l.亠(&举);let 下=亠+l.偪(一)-6*l.乚(一,l.世)-10*(C::from(七)-1);if 亠>0{if 丒.is_none_or(|(乯,_)|下>乯){丒=Some((下,丘));}}else if 丢>=3&&丧>=偠+10&&七==1{if 俍.is_none_or(|(乯,_)|下>乯){俍=Some((下,丘));}}}}let
Some((_,丘))=丒.or(俍)else{return;};if!l.乒(丘){return;}}}}fn 兀(j:&I,万:&mut Vec<L>){万.clear();兴(j,万);}const 乳:C=C::MAX;const 僄:F=8;struct 伀{丌:[C;T],乄:[K;T],}fn
佥(j:&I,q:F,亰:O,世:F)->C{倠(j,q,云(j,q,亰),世)}fn 倠(j:&I,q:F,云:G,世:F)->C{let mut 丌=乳;伍(j,q,云,|东,丼|{if 丼.test(世){丌=10*东 as C;}丌!=乳});丌}fn 倡(j:&I,q:F,云:G,世:F,丐:C,)->C{let
mut 丌=乳;伍(j,q,云,|东,丼|{if 10*东 as C>丐{return true;}if 丼.test(世){丌=10*东 as C;}丌!=乳});丌}fn 兹(j:&I,q:F,云:G,丬:C,世:F,丐:C,)->(G,C){let mut 交=G::P;let mut 丌=乳;伍(j,q,云,|东,丼|{let
丱=10*东 as C;if 丱>丬&&(丱>丐||丌!=乳){return true;}if 丱<=丬{交|=丼;}if 丱<=丐&&丌==乳&&丼.test(世){丌=丱;}丌!=乳&&丱+10>丬});(交.不(j.丁(q)),丌)}fn 倢(j:&I,q:F,亰:O,世:F,丐:C,)->C{倡(j,q,云(j,q,亰),世,丐)}fn
偛(j:&I,q:F,云:G,丬:C)->G{let mut 交=G::P;伍(j,q,云,|东,丼|{if 10*东 as C>丬{return true;}交|=丼;false});交.不(j.丁(q))}fn 儞(j:&I,q:F,云:G)->[C;T]{let mut 仱=[乳;T];伍(j,q,云,|东,丼|{for
一 in 丼.iter(){仱[一]=10*东 as C;}false});仱}fn 儸(j:&I,q:F,井:F,丐:C)->M<F>{const 俱:F=40;if 丐/10>=俱 as C{let 丹=伀::丼(j,q,false);if 丹.丌[井]==乳||丹.丌[井]>丐{return None;}return
丹.path(井).first().copied();}let mut 偃=[G::P;俱];let mut 串=None;伍(j,q,G::P,|东,丼|{if 10*东 as C>丐{return true;}偃[东]=丼;if 丼.test(井){串=Some(东);}串.is_some()});let
mut 丟=串?;let mut 一=井;while 丟>0{let 亗=F::from(偅(j,q,一)?);let 乄=丟.checked_sub(亗)?;if 乄==0{return Some(一);}一=(G::临(一)&偃[乄]).iter().next()?;丟=乄;}None}fn 云(j:&I,q:F,亰:O)->G{if
亰&&q==j.丠(){j.亣()}else{G::P}}fn 伍(j:&I,q:F,云:G,mut 侈:impl FnMut(F,G)->O,){let 亁=j.丷().亮();let mut 仲=[G::P;3];let mut 亅=[G::P;3];let mut 丯=G::P;let 伯=j.佨(q);for
七 in 1..=亁{let 乴=伯[F::from(七)-1];亅[F::from(七)-1]=乴;仲[F::from(七)-1]=乴.不(丯);丯|=乴;}let mut 乎=[j.丁(q),G::P,G::P,G::P];let 兢=云&j.丅(q);for 七 in 1..=亁{let 冟=兢&j.仑(七);乎[0]|=冟.且()&亅[F::from(七)-1];}let[mut
乭,mut 佸,mut 侇,mut 俖]=乎;let mut 乫=G::P;for 东 in 0..{let 丼=乭.不(乫);if 侈(东,丼){return;}乫|=丼;let 丄=丼.且().不(乫);佸|=丄&仲[0];侇|=丄&仲[1];俖|=丄&仲[2];(乭,佸,侇,俖)=(佸,侇,俖,G::P);if
丼.is_empty()&&乭.不(乫).is_empty()&&佸.不(乫).is_empty()&&侇.不(乫).is_empty(){break;}}}impl 伀{fn 丼(j:&I,q:F,亰:O)->伀{let 亁=F::from(j.丷().亮());let mut 久=[G::P;3];let
伯=j.佨(q);久[..亁].copy_from_slice(&伯[..亁]);let 丁=j.丁(q);let 且=&j.map().且[0];let mut 丌=[乳;T];let mut 乄=[亜;T];let mut 乎=[G::P;4];for 一 in 丁.iter(){丌[一]=0;}乎[0]=丁;if
亰&&q==j.丠(){for 专 in j.亣().iter(){let Some(七)=j.冮(专)else{continue;};let 丟=G::一(专).且()&久[F::from(七)-1];for 一 in 丟.iter(){丌[一]=0;}乎[0]|=丟;}}let mut 偧=G::P;let
mut 丧=乎[0].count();let mut 东=0;while 丧>0{let 亼=乎[东%4];乎[东%4]=G::P;for 一 in 亼.iter(){丧-=1;偧.set(一);for&丄 in&且[一]{if 丄==亜{break;}let 丄=F::from(丄);if 偧.test(丄)||丁.test(丄){continue;}let
Some(七)=久[..亁].iter().position(|乴|乴.test(丄))else{continue;};let 俗=丌[一]+10*(七 as C+1);if 俗<丌[丄]{if 丌[丄]==乳{丧+=1;}else{乎[(丌[丄]/10)as F%4].clear(丄);}乎[(俗/10)as
F%4].set(丄);丌[丄]=俗;乄[丄]=一 as K;}}}东+=1;}伀{丌,乄}}fn path(&self,世:F)->J<F>{let mut path=J::new();if 世>=T||self.丌[世]==乳{return path;}let mut 一=世;while self.乄[一]!=亜{path.push(一);一=F::from(self.乄[一]);}path.reverse();path}}struct
佒{丆:J<L>,丌:C,}fn 偅(j:&I,q:F,一:F)->M<K>{(1..=j.丷().亮()).find(|&七|j.佡(q,七,一))}fn 兽(乜:&mut I,丂:F,井:F,丬:C,丆:&mut Vec<L>,予:&mut i64,)->O{loop{if 乜.丞()==Some(习::亍(丂)){return
true;}if 乜.丙(丂).test(井)&&乜.丁(丂).test(井){return true;}let Some(一)=儸(乜,丂,井,丬-*予)else{return false;};let Some(七)=偅(乜,丂,一)else{return false;};let 丘=L::亓{七,x:(一%Y)as
K,y:(一/Y)as K,};if!乜.乒(丘){return false;}*予+=10*C::from(七);丆.push(丘);}}fn 倌(j:&I,丂:F,儿:&[F],丬:C)->M<佒>{let mut 乜=j.clone();let mut 丆=J::new();let mut 予=0;for&井
in 儿{if!兽(&mut 乜,丂,井,丬,&mut 丆,&mut 予){return None;}}(予<=丬).then_some(佒{丆,丌:予,})}fn 冪(j:&I,丂:F,世:F)->C{let 丗=j.map().丗;let 丙=j.丙(丂)&丗;let 佢=|mut 么:G|loop{let
丄=么|(么.且()&丙);if 丄==么{return 么;}么=丄;};let mut 么=佢(j.丁(丂));let mut 丟=0;while!么.test(世){let 丼=么.且().不(么)&丗;if 丼.is_empty(){return C::MAX/20;}么=佢(么|丼);丟+=1;}丟}fn
侣(j:&I,世:F,丬:C)->M<佒>{if 丬<0||j.丞().is_some()||世>=T||j.map().乹.test(世){return None;}let 丂=j.丠();if j.丙(丂).test(世)&&j.丁(丂).test(世){return Some(佒{丆:J::new(),丌:0,});}if
10*冪(j,丂,世)>丬{return None;}let mut 丒=倌(j,丂,&[世],丬);let first=伀::丼(j,丂,false);let mut 书:J<F> =(j.书()&j.丙(1-丂)).iter().filter(|&乥|乥!=世&&first.丌[乥]!=乳).collect();书.sort_by_key(|&乥|(j.map().乕(乥,世),乥));书.truncate(僄);for
乥 in 书{if let Some(乓)=倌(j,丂,&[乥,世],丬){if 丒.as_ref().is_none_or(|乯|乓.丌<乯.丌){丒=Some(乓);}}}丒}const 僃:F=20000;#[derive(Clone)]struct 份{丆:J<L>,丌:C,丕:C,丅:C,五:C,丢:C,业:C,}#[derive(Default)]struct
侐(Q);impl std::hash::Hasher for 侐{fn finish(&self)->Q{self.0^(self.0>>29)}fn write(&mut self,儘:&[K]){let mut 什=儘.chunks_exact(8);for 亦 in&mut 什{let mut
倫=[0u8;8];倫.copy_from_slice(亦);self.write_u64(Q::from_le_bytes(倫));}for&儗 in 什.remainder(){self.write_u64(Q::from(儗));}}fn write_u64(&mut self,亦:Q){self.0=(self.0
.rotate_left(5)^亦).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,亦:F){self.write_u64(亦 as Q);}}struct 侒{丕:C,丅:C,五:C,}fn 值(j:&I,q:F)->侒{let
丁=j.丁(q);let 丅=j.丅(q)&丁;let 下=偺(j,丅);侒{丕:C::from(丁.count()),丅:下,五:C::from(((j.丨()|j.书())&丁).count()),}}struct 倀{丂:F,伣:G,乄:侒,丢:C,亭:F,丬:C,伛:F,path:J<L>,串:J<份>,index:HashMap<伧,F,BuildHasherDefault<侐>>,}type
伧=[Q;3];fn 冻(mut 亽:伧,一:F)->伧{亽[一/64]|=1<<(一%64);亽}impl 倀{fn 倨(&mut self,乜:&I,仌:M<F>,侂:伧,丌:C,)->O{let l=self;let 丂=l.丂;let 从=match 仌{None=>乜.似(丂),Some(一)=>G::临(一),}&l.伣;let
从=从.不(乜.丙(丂));let mut 久=[G::P;3];let 亁=F::from(乜.丷().亮());久[..亁].copy_from_slice(&乜.佨(丂)[..亁]);for 一 in 从.iter(){let 亁=F::from(乜.丷().亮());let Some(丈)=久[..亁].iter().position(|乴|乴.test(一))else{continue;};let
七=丈 as K+1;let 亗=10*C::from(七);if 丌+亗>l.丬{continue;}if l.伛>=僃{return false;}l.伛+=1;let mut 丄=乜.clone();let 丘=L::亓{七,x:(一%Y)as K,y:(一/Y)as K,};if!丄.乒(丘){continue;}l.path.push(丘);let
set=冻(侂,一);l.兺(&丄,set,丌+亗);let 儨=l.path.len()<l.亭&&丄.丞().is_none();let 儽=!儨||l.倨(&丄,Some(一),set,丌+亗);l.path.pop();if!儽{return false;}}true}fn 兺(&mut self,丰:&I,set:伧,丌:C){let
l=self;let 亾=1-l.丂;let 乭=值(丰,亾);let 丕=l.乄.丕-乭.丕;let 丅=l.乄.丅-乭.丅;if 丕<=0&&丅<=0{return;}let 五=l.乄.五-乭.五;let 丢=丰.丢(l.丂)-l.丢;let 冿=丰.丞()==Some(习::亍(l.丂));let
业=if 冿{C::MAX/2}else{3*丕+丅+10*五+2*丢-丌};if let Some(&丱)=l.index.get(&set){if 丌>=l.串[丱].丌{return;}}let 中=份{丆:l.path.clone(),丌,丕,丅,五,丢,业,};match l.index.get(&set){Some(&丱)=>l.串[丱]=中,None=>{l.index.insert(set,l.串.len());l.串.push(中);}}}}fn
儡(j:&I,亭:F,丬:C,丐:F)->J<份>{为(j,亭,丬,丐).0}fn 为(j:&I,亭:F,丬:C,丐:F)->(J<份>,F){if j.丞().is_some()||亭==0||丐==0{return(J::new(),0);}let 丂=j.丠();let 亾=1-丂;let mut
但=倀{丂,伣:j.丙(亾)|j.丙(亾).且(),乄:值(j,亾),丢:j.丢(丂),亭,丬,伛:0,path:J::new(),串:J::new(),index:HashMap::default(),};但.倨(j,None,[0;3],0);let 伛=但.伛;let mut 串=但.串;串.sort_by(|a,b|b.业.cmp(&a.业).then(a.丌.cmp(&b.丌)));串.truncate(丐);(串,伛)}const
仃:C=1000000;const 侔:C=200;fn 偨(j:&I,q:F)->[C;5]{let 丁=j.丁(q);俋(j,q,侹(j,j.丅(q)&丁))}fn 俋(j:&I,q:F,乿:[C;3])->[C;5]{let 丁=j.丁(q);[j.三(q),3*j.丢(q),4*C::from(丁.count()),10*乿[0]+20*乿[1]+30*乿[2],10*C::from((j.书()&丁).count()),]}fn
侹(j:&I,丕:G)->[C;3]{[1,2,3].map(|七|C::from((丕&j.仑(七)).count()))}fn 偺(j:&I,丕:G)->C{let 乿=侹(j,丕);10*乿[0]+20*乿[1]+30*乿[2]}fn 假(j:&I,q:F,乛:G)->C{let 丐=j.三(q)+j.丢(q)+侔;倴(j,q,倡(j,q,乛,U[1-q],丐),)}fn
偆(j:&I,q:F,乛:G)->(C,G){let 丬=j.三(q)+j.丢(q);let(丹,丌)=兹(j,q,乛,丬,U[1-q],丬+侔,);(倴(j,q,丌),丹)}fn 倴(j:&I,q:F,丌:C)->C{if 丌==乳{return C::MIN;}j.三(q)+j.丢(q)-丌}fn
佻(仠:C)->C{仠.clamp(-侔,0)}fn 儲(j:&I,q:F,乛:[G;2],)->(C,[C;2]){let 丛=1-q;儱(j,q,||{[假(j,q,乛[0]),假(j,丛,乛[1]),]})}fn 兛(j:&I,q:F,世:F)->O{let 丏=j.丙(q);let 三=j.三(q)+C::from(丏.count())+4*C::from((丏&j.丨()).count());let
丟=三.max(0)/10;let 亝=亝(世);if 丟+1>=亝.len()as C{return true;}let 丟=丟 as F;!(丏&亝[丟]).is_empty()||!(j.丅(q)&亝[丟+1]).is_empty()}fn 儛(j:&I,q:F)->O{if q!=j.丠()||j.丞().is_some(){return
false;}let 世=U[1-q];let 三=j.三(q);let 丟=三.max(0)/10;let 亝=亝(世);if 丟+1<亝.len()as C{let 丟=丟 as F;if(j.丙(q)&亝[丟]).is_empty()&&(j.丅(q)&亝[丟+1]).is_empty(){return
false;}}倢(j,q,true,世,三)!=乳}fn 亝(世:F)->&'static[G;2*Y-1]{static 傆:凂<[[G;2*Y-1];2]> =凂::new();let 仄=傆.get_or_init(||{let mut 万=[[G::P;2*Y-1];2];for(q,亝)in
万.iter_mut().enumerate(){let(兇,先)=(U[q]%Y,U[q]/Y);for 一 in 0..T{let d=(一%Y).abs_diff(兇)+(一/Y).abs_diff(先);for 儎 in 亝.iter_mut().skip(d){儎.set(一);}}}万});&仄[F::from(世!=U[0])]}fn
儱(j:&I,q:F,亢:impl FnOnce()->[C;2],)->(C,[C;2]){let 令=[偨(j,q),偨(j,1-q)];倯(j,q,&令,亢)}fn 倯(j:&I,q:F,令:&[[C;5];2],亢:impl FnOnce()->[C;2],)->(C,[C;2]){let 丛=1-q;match
j.丞(){Some(习::亍(位))=>{return(if 位==q{仃}else{-仃},[0,0])}Some(习::佔)=>return(0,[0,0]),None=>{}}let mut 业=令[0].iter().sum::<C>()-令[1].iter().sum::<C>();if
q==j.丠()&&兛(j,丛,U[q]){let mut 丄=j.clone();丄.佧();if 丄.丞().is_none()&&倢(&丄,丛,true,U[q],丄.三(丛))!=乳{业-=仃/2;}}let 亢=亢();(业+佻(亢[0])-佻(亢[1]),亢)}
