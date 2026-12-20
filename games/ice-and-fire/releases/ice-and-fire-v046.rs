// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type K=u8;type 住=u16;type Z=u32;type Q=u64;type 伥=u128;type 仂=i32;type C=i64;type 乻=f64;type O=bool;type 乩=String;type 习=Instant;type J<T>=Vec<T>;type
M<T>=Option<T>;use std::cell::RefCell as 仕;use std::cmp::Ordering::Equal as 俜;use std::cmp::Ordering::Greater as 保;use std::cmp::Ordering::Less as 俞;use
std::cmp::Reverse as 伦;use std::env::var as 净;use std::sync::OnceLock as 凁;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const
傭:O=true;fn 元(j:&I,一:F,俖:C,为:G,乕:C)->O{let 丂=j.丟();let 丷=1-丂;let 倿=傭&&乕<=j.三(丷)+2*j.丢(丷).max(0);let 伤=G::一(一)|G::一(一).且();if!倿&&(伤&为).is_empty(){return
false;}let(x,y)=亚(一);let mut 丱=j.clone();if!丱.乔(L::些{x,y}){return false;}if 俕(&丱,丂)<俖{return true;}倿&&佥(&丱,丷,false,U[丂])>乕}const 僘:K=2;const 僯:K=1;const
傜:K=2;const 傓:O=false;fn 偬(j:&I,丷:F)->[C;T]{儞(j,丷,乙(j,丷))}fn 値(丫:G,仲:&[C;T])->G{let 予=丫.iter().map(|一|仲[一]).max();let mut 丒=G::P;for 一 in 丫.iter(){if Some(仲[一])==予{丒.丨(一);}}丒}fn
儥(j:&I,丂:F,兗:G,一:F)->O{let 伽=!j.丙(丂).test(一)&&!j.丙(1-丂).test(一);伽&&(G::一(一).且()&兗.不(j.丙(丂))).is_empty()}const 俵:F=4;const 侍:F=5;#[derive(Clone)]enum 乂{仿(L),仗(J<L>),}impl
乂{fn 丆(&self)->&[L]{match self{乂::仿(丘)=>std::slice::from_ref(丘),乂::仗(丆)=>丆,}}}fn 亚(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 儼(j:&I,万:&mut Vec<乂>){侯(j,万,Some((侍,俵)));}fn
侯(j:&I,万:&mut Vec<乂>,侻:M<(F,F)>){万.clear();if j.丝().is_some(){return;}let 丂=j.丟();let 亂=j.丸().亯();let mut 乆=[G::P;4];let 估=j.佨(丂);for 七 in 1..=亂{乆[F::from(七)]=估[F::from(七)-1];}for
专 in j.交().iter(){let Some((並,七))=j.仫(专)else{continue;};let 丞=G::一(专).且()&乆[F::from(七)];for 也 in 丞.iter(){let(x,y)=亚(也);万.push(乂::仿(L::亨{並,x,y}));}}let
三=j.三(丂);let 丁=j.丁(丂);let 丯=j.似(丂);let 冨=match 僘{0=>丯,1=>{let 伯=j.map().丗.不(丁).且()&丁;丯.不(丁)|伯}_=>丯.不(丁),};for 七 in 1..=亂{let 丌=10*C::from(七);if 三<丌{break;}let
mut 丕=冨&乆[F::from(七)];for 兙 in 1..七{丕=丕.不(乆[F::from(兙)]);}let 冒=傓&&七==1&&j.乀()>=伪;for 一 in 丕.iter(){if 冒&&儥(j,丂,乆[1],一){continue;}let(x,y)=亚(一);万.push(乂::仿(L::井{七,x,y}));}}if
三>=亶{let 乃=j.丙(丂)&丯&j.仞();if j.丸().佝(){let mut 丫=乃&j.map().丫;if 丫.count()>=2{丫=値(丫,&偬(j,1-丂));}for 一 in 丫.iter(){let(x,y)=亚(一);万.push(乂::仿(L::亷{x,y}));}}if
j.丸().伭(){let 伯=j.map().丗.不(j.丙(丂)).且();let 丕=(乃&伯).不(j.map().丫);let 为=为(j,1-丂);let 俖=C::from((为&j.丁(丂)).count());let 乕=佥(j,1-丂,false,U[丂]);let 乐={G::P};for
一 in 丕.iter().filter(|&一|{let 伤=G::一(一)|G::一(一).且();!(伤&乐).is_empty()||元(j,一,俖,为,乕)}){let(x,y)=亚(一);万.push(乂::仿(L::些{x,y}));}}}let 兂=match 僯{1=>亶,2=>10,_=>C::MAX,};if
三>=兂{let 为=为(j,1-丂);let 伽=j.map().丗.不(j.丙(丂)|j.丙(1-丂));for 专 in(j.交()&为).iter(){let Some((並,七))=j.仫(专)else{continue;};let 丞=G::一(专).且()&乆[F::from(七)]&伽;let(侭,侮)=亚(专);let
伐={if j.map().丫.test(专){continue;}L::些{x:侭,y:侮}};for 也 in 丞.iter(){let(x,y)=亚(也);万.push(乂::仗(vec![L::亨{並,x,y},伐]));}}}if 三>=亶&&j.丸().伭(){儵(j,&乆,万);}if
let Some((侷,丐))=侻{for 丮 in 倧(j,侷,三,丐){if 丮.丆.len()>1{万.push(乂::仗(丮.丆));}}}if let Some(乕)=侣(j,U[1-丂],三){if 乕.丆.len()>1{万.push(乂::仗(乕.丆));}}}fn 儵(j:&I,乆:&[G;4],万:&mut
Vec<乂>){let 丂=j.丟();let 丷=1-丂;let 为=为(j,丷);let 丣=j.丙(丂);let 丑=j.丙(丷);let 伯=丑.且();let 丫=j.map().丫;for 专 in(j.交()&为&j.丁(丂)).iter(){if 丫.test(专){continue;}let
Some((並,七))=j.仫(专)else{continue;};let 儌=j.map().乗(专,U[丷]);let 丞=G::一(专).且()&乆[F::from(七)];let(侭,侮)=亚(专);for 也 in 丞.iter(){let 依=match 傜{1=>丣.test(也)&&j.map().乗(也,U[丷])>儌,2=>丣.test(也)&&伯.test(也),_=>丣.test(也)||(丑.test(也)&&也!=U[丷]),};if!依{continue;}let(x,y)=亚(也);万.push(乂::仗(vec![L::亨{並,x,y},L::些{x:侭,y:
侮},]));}}}const 倀:F=1<<10;const 侘:F=40;type 傛=([Q;侘],J<份>);thread_local!{static 俢:RefCell<J<M<傛>>> =RefCell::new(vec![None;倀]);}fn 倧(j:&I,亮:F,丬:C,丐:F)->J<份>{let(亾,hash)=亾(j,亮,丬,丐);let
乥=(hash as F)&(倀-1);let 仌=俢.with(|c|match&c.borrow()[乥]{Some((k,丳))if*k==亾=>Some(丳.clone()),_=>None,});if let Some(丳)=仌{return 丳;}let 丳=儡(j,亮,丬,丐);俢.with(|c|c.borrow_mut()[乥]=Some((亾,丳.clone())));丳}fn
亾(j:&I,亮:F,丬:C,丐:F)->([Q;侘],Q){let 丂=j.丟();let 亿=1-丂;let 偰=j.丅(丂).不(j.丁(丂));let 享=j.丅(亿)|偰;let mut k=[0u64;侘];let mut i=0;let mut 乤=|b:G|{k[i..i+3].copy_from_slice(&b.仁());i+=3;};乤(j.丙(亿));乤(j.丁(亿));乤(j.丅(亿));for
七 in 1..=3u8{乤(j.仒(七)&享);}乤(j.丩());乤(j.乧());乤(j.丙(丂));乤(j.丁(丂));乤(偰);乤(j.map().丗);k[36]=j.三(丂)as Q;k[37]=j.丢(丂)as Q;k[38]=丬 as Q;let 丝=match j.丝(){None=>0,Some(乡::佔)=>1,Some(乡::于(位))=>2+位
as Q,};k[39]=丂 as Q|(j.丸()as Q)<<2|丝<<8|(亮 as Q)<<16|(丐 as Q)<<32;let mut h:Q=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
伪:Z=8;const 俷:K=2;const 倃:C=6;fn 冠(j:&I,q:F,丣:G,丑:G)->C{let(丑,丣)=(C::from(丑.count()),C::from(丣.count()));{return 倃*(丑-丣)/4;}}const 傴:C=50;fn 児(j:&I,q:F,乙:&[G;2],伞:&[G;2],)->C{let
人=j.丟();let(侳,儆)=if 人==q{(1,0)}else{(0,1)};let 偂=乙[侳]&伞[儆];if 偂.is_empty(){return 0;}let 亐=1-人;let 丬=j.三(亐)+j.丢(亐);let 仅=俄(j,亐,乙[侳],丬);let safe=俄(j,亐,乙[侳].不(偂),丬);let
众=C::from((仅.不(safe)&j.丁(人)).count());let 偞=倃*(100-傴)*众/400;if 人==q{偞}else{-偞}}fn 乙(j:&I,q:F)->G{侾(j,q,俷)}fn 侾(j:&I,q:F,专:K)->G{let mut 乙=G::P;if 专>3{return
乙;}for 七 in 专.max(1)..=3{乙|=j.仒(七);}乙&j.丅(q)&j.丁(q)}fn 为(j:&I,举:F)->G{let 丬=j.三(举)+j.丢(举);俄(j,举,乙(j,举),丬)}fn 亇(j:&I,q:F)->G{为(j,1-q)&j.丁(q)}fn 俕(j:&I,q:F)->C{C::from(亇(j,q).count())}const
俶:C=3;fn 兞(丕:C)->C{丕/俶}const 僊:C=60;fn 丩(j:&I,q:F,亇:G)->C{let 丁=j.丁(q);let 仅=j.丩()&丁;let safe=C::from(仅.不(亇).count());let 乐=C::from((仅&亇).count());let
丕=C::from(丁.count());let 們=if j.乀()<=傘{丕/傗+傖}else{兞(丕)};們*safe+們*僊*乐/100}fn 偳(j:&I,q:F)->C{{return 0;}}const 傘:Z=15;const 傖:C=4;const 傗:C=俶;const 僩:C=2;const
僪:K=2;fn 偽(j:&I,q:F)->C{let 丁=j.丁(q);let 丷={j.丁(1-q)};let 丈=俍(丁,丷,q,倆);let 仌=倅.with(|乼|{let 乥=&乼.borrow()[丈];(乥.0==丁&&乥.1==丷&&乥.2==q as K+1).then_some(乥.3)});if
let Some(下)=仌{return 下;}let 下={冷(j,q,丁,丷)};倅.with(|乼|乼.borrow_mut()[丈]=(丁,丷,q as K+1,下));下}fn 俍(丁:G,丛:G,q:F,冎:F)->F{let[a,b,c]=丁.仁();let[e,f,g]=丛.仁();let
mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^q as Q).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;(hash
as F)&(冎-1)}fn 冷(j:&I,q:F,丁:G,丷:G)->C{let 中=U[q];if!丁.test(中){return 0;}let 丮=佄(丁).不(G::一(中));if 丮.is_empty(){return 0;}let 丗=j.map().丗;let mut 丯=丷&丗;for
_ in 0..僪{丯=(丯|丯.且())&丗;}let 乷=丮&丯;if 乷.is_empty(){return 0;}let 丈=俍(丁,乷,q,俱);let 仌=俰.with(|乼|{let 乥=&乼.borrow()[丈];(乥.0==丁&&乥.1==乷&&乥.2==q as K+1).then_some(乥.3)});if
let Some(下)=仌{return 下;}let 下=偾(丁,中,乷);debug_assert_eq!(下,冸(丁,中,丯));俰.with(|乼|乼.borrow_mut()[丈]=(丁,乷,q as K+1,下));下}const 倆:F=1<<15;const 俱:F=1<<12;thread_local!{static
倅:仕<J<(G,G,K,C)>> =仕::new(vec![(G::P,G::P,0,0);倆]);static 俰:仕<J<(G,G,K,C)>> =仕::new(vec![(G::P,G::P,0,0);俱]);}fn 佄(丁:G)->G{let n=丁.佇();let s=丁.佈();let
e=丁.俉();let w=丁.俊();let 兤=e.佇();let 內=w.佇();let 円=e.佈();let 军=w.佈();let 免=[n&兤&e,e&円&s,s&军&w,w&內&n];let 仔=|a:G,b:G|(a|b).不(a&b);let 倊=|[a,b,c,d]:[G;4]|{let(偣,倔)=(仔(a,b),a&b);let(偤,倖)=(仔(c,d),c&d);let
t=偣&偤;let 倕=仔(倔,倖);(仔(偣,偤),仔(倕,t),(倔&倖)|(t&倕))};let(兄,债,充)=倊([n,e,s,w]);let(儫,倫,儬)=倊(免);let 倎=儫.不(兄);let 傃=仔(债,倫);let 儢=仔(傃,倎);let 儍=倫.不(债)|倎.不(傃);let
儣=仔(仔(充,儬),儍);丁&(儢|儣)}fn 冸(丁:G,中:F,丯:G)->C{if!丁.test(中){return 0;}let 丧=(佄(丁)&丯).不(G::一(中));let 下=偾(丁,中,丧);debug_assert_eq!(下,冹(丁,中,丯));下}fn 偾(丁:G,中:F,mut
丧:G)->C{if!丁.test(中){return 0;}let 乚=丁.count();let mut 乷=0i64;let mut 予=0i64;let mut 倉=|严:G|{let 丮=C::from(乚-1-严.count());if 丮>0{乷+=4;予=予.max(4*丮);}};let
mut 丰=G::一(中);while!丧.is_empty(){let 亁=(丰.且()&丁).不(丰);if 亁.is_empty(){for _ in 丧.iter(){倉(丰);}break;}for v in(亁&丧).iter(){let 之=丁.不(G::一(v));let mut 严=丰;loop{let
丄=(严|严.且())&之;if 丄==严{break;}严=丄;}倉(严);}丧=丧.不(亁);丰|=亁;}(乷+予)/4}fn 冹(丁:G,中:F,丯:G)->C{if!丁.test(中){return 0;}let 乚=丁.count();let mut 乷=0i64;let mut 予=0i64;for
v in(佄(丁)&丯).iter(){if v==中{continue;}let 之=丁.不(G::一(v));let mut 严=G::一(中);loop{let 丄=(严|严.且())&之;if 丄==严{break;}严=丄;}let 丮=C::from(乚-1-严.count());if 丮>0{乷+=4;予=予.max(4*丮);}}(乷+予)/4}fn
冊(j:&I,q:F)->C{僩*(偽(j,1-q)-偽(j,q))}const 傑:C=4;const 傐:C=0;const 傒:C=0;#[derive(Clone,Copy,PartialEq)]struct 亸{all:G,仑:G,任:G,}impl 亸{fn 令(j:&I,举:F)->亸{{return
亸{all:G::P,仑:G::P,任:G::P,};}}fn 丌(&self,丕:G)->C{10*C::from((self.all&丕).count())+10*C::from((self.仑&丕).count())+10*C::from((self.任&丕).count())}}fn 倲(丁:G,中:F,亇:G,丅:亸)->C{if!丁.test(中){return
0;}let 丧=(佄(丁)&亇).不(G::一(中));if 丧.is_empty(){return 0;}let 丈=俍(丁,丧|丅.all,中.min(1),俤);let 仌=俣.with(|乼|{let 乥=&乼.borrow()[丈];(乥.0==丁&&乥.1==丧&&乥.2==丅).then_some(乥.3)});if
let Some(下)=仌{return 下;}let 下=兠(丁,中,丧,丅);俣.with(|乼|乼.borrow_mut()[丈]=(丁,丧,丅,下));下}const 俤:F=1<<12;const 像:(G,G,亸,C)=(G::P,G::P,亸{all:G::P,仑:G::P,任:G::P,},-1,);thread_local!{static
俣:仕<J<(G,G,亸,C)>> =仕::new(vec![像;俤]);}fn 兠(丁:G,中:F,mut 丧:G,丅:亸)->C{let 亘=|众:G|{傑*C::from(众.count())+4*傒*丅.丌(众)/100};let mut 予=0i64;let mut 丰=G::一(中);while!丧.is_empty(){let
亁=(丰.且()&丁).不(丰);if 亁.is_empty(){for v in 丧.iter(){予=予.max(亘(丁.不(丰|G::一(v))));}break;}for v in(亁&丧).iter(){let 之=丁.不(G::一(v));let mut 严=丰;loop{let 丄=(严|严.且())&之;if
丄==严{break;}严=丄;}予=予.max(亘(之.不(严)));}丧=丧.不(亁);丰|=亁;}予}fn 償(j:&I,q:F,丣:G,丑:G)->C{let 乸=|举:F|{if 举==j.丟(){100}else{傐}};let 丷=1-q;let 亡=if 乸(q)==0{0}else{倲(j.丁(丷),U[丷],丑,亸::令(j,丷),)};let
兘=if 乸(丷)==0{0}else{倲(j.丁(q),U[q],丣,亸::令(j,q),)};(亡*乸(q)-兘*乸(丷))/400}const 債:C=25;fn 兏(j:&I,q:F,丣:G,丑:G)->C{let 人=j.丟();let(丕,冲)=if 人==q{(丑,1-q)}else{(丣,q)};let
亴=j.丅(冲)&丕;let 七=(1..=3u8).rev().find(|&七|!(亴&j.仒(七)).is_empty());let 下=七.map_or(0,|七|債*10*C::from(七)/100);if 人==q{下}else{-下}}const 俿:C=0;const 僧:Z=12;fn
冬(丕:G,丵:G)->G{let(n,s)=(丵.佈(),丵.佇());let(e,w)=(丵.俉(),丵.俊());丕&((n&(s|e|w))|(s&(e|w))|(e&w))}fn 儠(丁:G,中:F,亇:G)->G{if!丁.test(中){return G::P;}let mut 万=G::P;for
v in(佄(丁)&亇).不(G::一(中)).iter(){let 之=丁.不(G::一(v));let mut 严=G::一(中);loop{let 丄=(严|严.且())&之;if 丄==严{break;}严=丄;}万|=之.不(严);}万}fn 冁(j:&I,举:F,亇:G)->G{let 丁=j.丁(举);let
俆=冬(丁,j.丙(1-举));if 俆.is_empty(){return 俆;}俆.不(儠(丁,U[举],亇))}const 俾:C=0;fn 冃(j:&I,q:F,丣:G,丑:G)->C{if(俿==0&&俾==0)||j.乀()>僧{return 0;}let 人=j.丟();let mut
乚=0;for(举,佃)in[(1-人,俿),(人,俾)]{if 佃==0{continue;}let 亇=if 举==q{丣}else{丑};let 下=佃*C::from(冁(j,举,亇).count());乚+=if 举==q{下}else{-下};}乚}fn 倨(j:&I,q:F)->C{if
j.三(q)+j.丢(q)>=0{return 0;}偺(j,j.丅(q)&j.丁(q))}const 傿:C=15;const 儂:[C;2]=[3,1];const 儀:[C;2]=[4,20];fn 佷(j:&I,q:F)->[C;3]{侹(j,j.丅(q)&j.丁(q))}#[cfg(any(test,feature="analysis"))]fn
准(j:&I,q:F)->C{俑(佷(j,q))}fn 俑([_,偹,任]:[C;3])->C{let 倏=|七:F|(3-儂[七])*儀[七];-傿*偹+倏(0)*偹+倏(1)*任}const 催:C=0;const 傯:C=3;const 傮:C=100;fn 偭(仡:C)->C{if 仡<0{return
0;}催+傯*仡.min(傮)/2}const 侓:K=2;const 俯:C=1;const 修:C=3;const 傱:K=3;fn 亐(j:&I,q:F)->C{let 丗=j.map().丗;let mut 丅=G::P;for 七 in 1..=傱.min(3){丅|=j.仒(七);}let
丅=丅&j.丅(q)&j.丁(q);if 丅.is_empty(){return 0;}let mut 仓=丗.不(j.丙(q));let mut 享=G::P;let mut 丞=0;for 乗 in 1..=修{仓=(仓|仓.且())&丗;let 亽=(丅&仓).不(享);丞+=(乗-1)*C::from(亽.count());享|=亽;if
享==丅{return 俯*丞;}}丞+=修*C::from(丅.不(享).count());俯*丞}const 僶:C=1;const 僳:Z=7;const 僲:C=2;const 僴:O=false;const 僵:C=0;fn 侀(j:&I,q:F)->C{冚(j,q,(僶,僳,僲,僴,僵),)}fn
冚(j:&I,q:F,(东,专,仇,伐,偔):(C,Z,C,O,C),)->C{if 东==0||j.乀()<专{return 0;}let 丗=j.map().丗;let mut 丅=j.丅(q)&j.丁(q)&j.仒(1);if 伐{let mut 丯=j.丅(1-q);for _ in 0..2{丯=(丯|丯.且())&丗;}丅=丅.不(丯);}if
丅==G::P{return 0;}let 偶=j.了(q,1).不(j.丙(q));let 兿=j.丙(q)|偶;let mut 仓=偶;let mut 享=G::P;let mut 丞=0;let mut 偕=0;for 乗 in 1..仇{仓=(仓|仓.且())&兿;let 亽=(丅&仓).不(享);丞+=(乗-1)*C::from(亽.count());if
乗==1&&偔!=0&&q==j.丟(){偕=C::from((亽&j.交()).count());}享|=亽;if 享==丅{break;}}丞+=(仇-1)*C::from(丅.不(享).count());东*丞+偔*偕}fn 今(j:&I,q:F)->C{{return 0;}}fn 倥(j:&I,q:F)->C{{return
0;}}fn 偫(j:&I,q:F,亇:G)->C{{return 0;}}const 傷:C=4;const 傸:C=4;#[cfg(any(test,feature="analysis"))]fn 伜(j:&I,q:F)->C{if j.乀()<伪{return 0;}偑(佷(j,q))}fn 偐(j:&I,亀:[C;3])->C{if
j.乀()<伪{return 0;}偑(亀)}fn 偑([六,_,_]:[C;3])->C{傸*(六-傷).max(0)}const 儃:C=8;fn 乢(j:&I,q:F)->(G,G){let 丁=j.丁(q);let 京=丁&j.丙(1-q).且();let 乧=j.乧()&丁;(京,京&(乧|乧.且()))}fn
偼(j:&I,q:F)->C{if(j.乧()&j.丁(q)).is_empty(){return 0;}儃*C::from(乢(j,q).1 .count())}const 傢:C=4;const 傡:C=0;const 傣:Z=14;const 傠:C=2;fn 仼(j:&I,q:F)->C{{return
0;}}struct 俭{丗:G,乿:G,乫:G,}thread_local!{static 傤:仕<M<俭>> =const{仕::new(None)};}fn 儾(j:&I)->(G,G){傤.with(|一|{let mut 乨=一.borrow_mut();let 丗=j.map().丗;if
乨.as_ref().is_none_or(|z|z.丗!=丗){let 仹=仹(j);let mut 乿=G::P;for c in 丗.iter(){if 仹[c]<=傠{乿.丨(c);}}*乨=Some(俭{丗,乿,乫:佴(j),});}乨.as_ref().map_or((G::P,G::P),|z|(z.乿,z.乫))})}fn
亗(j:&I,q:F)->C{if j.乀()>傣{return 0;}let(乿,乫)=儾(j);let mut 乚=0;let 丶=|乵:G|C::from(乵.count());let(乁,丑)=(j.丁(q),j.丁(1-q));乚+=傢*(丶(乁&乿)-丶(丑&乿));乚+=傡*(丶(乁&乫)-丶(丑&乫));乚}fn
儹(j:&I,q:F)->C{{return 0;}}const 傺:C=20;const 傻:M<Z> =Some(45);const 傹:M<Z> =Some(30);fn 倶(j:&I,q:F)->C{let 任=j.丅(q)&j.丁(q)&j.仒(3);C::from((任&j.丁(1-q).且()).count())}fn
兑(j:&I,q:F)->C{let 乃=j.map().丗.不(j.丙(0)|j.丙(1)).count();let 乐=|儻:M<Z>|儻.is_some_and(|儋|乃<=儋);let mut 件=0;if 乐(傻){件+=倶(j,q);}if 乐(傹){件-=倶(j,1-q);}傺*件}const
伃:F=17;const 億:M<C> =Some(1000);const 倇:[C;伃]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const 俺:(Z,Z)=(5,15);const 俻:[C;伃]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const
僚:O={let mut i=0;let mut 倪=false;while i<伃{倪|=俻[i]!=倇[i];i+=1;}倪};fn 亙(侃:C,仮:C)->C{if 仮==100{侃}else{侃*仮/100}}fn 儯(j:&I,q:F)->C{let(亾,hash)=儰(j,q);let 乥=(hash
as F)&(俪-1);let 仌=俩.with(|乼|{let 乼=乼.borrow();let(k,v)=&乼[乥];(*k==亾).then_some(*v)});if let Some(下)=仌{return 下;}let 与=j.乀();let 乲=if 僚&&(俺.0..=俺.1).contains(&与){&俻}else{&倇};let
下=倯(j,q,乲);俩.with(|乼|乼.borrow_mut()[乥]=(亾,下));下}const 俪:F=1<<12;const 何:F=45;thread_local!{static 俩:仕<J<([Q;何],C)>> =仕::new(vec![([Q::MAX;何],0);俪]);}fn
儰(j:&I,q:F)->([Q;何],Q){let mut k=[0u64;何];let mut i=0;let mut 乤=|b:G|{k[i..i+3].copy_from_slice(&b.仁());i+=3;};for s in 0..2{乤(j.丙(s));乤(j.丁(s));乤(j.丅(s));}for
七 in 1..=3u8{乤(j.仒(七));}乤(j.丩());乤(j.乧());乤(j.交());乤(j.map().丗);乤(j.map().丫);k[39]=j.三(0)as Q;k[40]=j.三(1)as Q;k[41]=j.丢(0)as Q;k[42]=j.丢(1)as Q;k[43]=(q
as Q)|(j.丟()as Q)<<2|(j.丸()as Q)<<4|Q::from(j.乀())<<8;let 丝=match j.丝(){None=>0,Some(乡::佔)=>1,Some(乡::于(位))=>2+位 as Q,};k[44]=丝;let mut h:Q=0;for&i in&傩{h=h.wrapping_add(k[i].wrapping_mul((2*i
as Q+1).wrapping_mul(0x9e3779b97f4a7c15)),);}h=(h^(h>>31)).wrapping_mul(0x517cc1b727220a95);(k,h^(h>>29))}const 傩:[F;29]=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,27,28,29,30,31,32,39,40,41,42,43,];#[inline(always)]fn
倯(j:&I,q:F,w:&[C;伃])->C{let 乙=[侾(j,q,侓),侾(j,1-q,侓),];let 侬=俷==侓;let mut 伞=[G::P;2];let 亀=[佷(j,q),佷(j,1-q)];let 以=[俌(j,q,亀[0]),俌(j,1-q,亀[1]),];let(业,亣)=if
侬{倰(j,q,&以,||{let(丣,兯)=假(j,q,乙[0]);let(丑,冞)=假(j,1-q,乙[1]);伞=[兯,冞];[丣,丑]})}else{儲(j,q,乙)};let 偮=偭(亣[0])-偭(亣[1]);if j.丝().is_some(){return 业+偮;}let 业=match
億{Some(佃)if 儛(j,j.丟())=>{let 业=if q==j.丟()&&业<=-仄/4{业+仄/2}else{业};if q==j.丟(){业+佃}else{业-佃}}_=>业,};let mut 业=业+亙(偮,w[6]);if w[..6].iter().any(|&x|x!=100){for(i,&仮)in
w.iter().enumerate().take(5){let 佺=以[0][i]-以[1][i];业+=亙(佺,仮)-佺;}let 偙=佻(亣[0])-佻(亣[1]);业+=亙(偙,w[5])-偙;}let(丣,丑)=if 侬{(伞[1]&j.丁(q),伞[0]&j.丁(1-q),)}else{(亇(j,q),亇(j,1-q))};业-侀(j,q)+侀(j,1-q)-今(j,q)+今(j,1-q)-倥(j,q)+倥(j,1-q)-偐(j,亀[0])+偐(j,亀[1])-偳(j,q)+偳(j,1-q)+偫(j,q,丣)-偫(j,1-q,丑)+亙(-2*倨(j,q)+2*倨(j,1-q),w[
7])+亙(冊(j,q),w[8])+亙(俑(亀[0])-俑(亀[1]),w[9],)+亙(-亐(j,q)+亐(j,1-q),w[10])+亙(冠(j,q,丣,丑)+if 侬{児(j,q,&乙,&伞)}else{0},w[11],)+亙(丩(j,q,丣)-丩(j,1-q,丑),w[12],)+亙(偼(j,q)-偼(j,1-q),w[13])+亙(亗(j,q),w[14])+亙(仼(j,q),w[15])+亙(儹(j,q),w[16])+兑(j,q)+償(j,q,丣,丑)+兏(j,q,丣,丑)+冃(j,q,丣,丑)}const
僉:Z=16;const 傳:K=0;const 備:K=0;const 傚:Z=20;const 僭:K=0;fn 倱(与:Z)->O{(伪..=傚).contains(&与)}fn 兊(与:Z)->O{(伪..=僉).contains(&与)}fn 冂(j:&I)->G{let 丂=j.丟();(j.丁(丂)&j.仞()&j.map().丫).不(为(j,1-丂))}fn
儝(j:&I)->M<F>{let 丫=冂(j);if 丫.is_empty(){return None;}let 仲=偬(j,1-j.丟());値(丫,&仲).iter().next()}fn 冓(j:&I)->(I,J<L>){let mut 丱=j.clone();let mut 丩=J::new();{return(丱,丩);}}fn
兌(j:&I)->(I,J<L>){let mut 丱=j.clone();let mut 丩=J::new();{return(丱,丩);}}fn 冇(j:&I)->(I,J<L>){{return(j.clone(),J::new());}}fn 佞(j:&I,丆:&[L])->M<I>{let
mut 丄=j.clone();丆.iter().all(|&c|丄.乔(c)).then_some(丄)}fn 冦(j:&I,上:&[L])->J<L>{let 丂=j.丟();let mut 上=上.to_vec();for i in 0..上.len(){if!matches!(上[i],L::些{..}){continue;}let
mut 傁=上.clone();傁.remove(i);let(Some(傀),Some(傂))=(佞(j,&上),佞(j,&傁))else{continue;};if 俕(&傂,丂)>俕(&傀,丂)||佥(&傂,1-丂,false,U[丂])<佥(&傀,1-丂,false,U[丂]){continue;}let
Some(乒)=佞(j,&上[..i]).and_then(|串|儝(&串))else{continue;};let(x,y)=亚(乒);let mut 丿=上.clone();丿[i]=L::亷{x,y};if 佞(j,&丿).is_some(){上=丿;}}上}struct 價{凇:僿,丅:J<(Z,F,[K;傶])>,}const
佐:F=1;const 僟:F=2;const 俧:M<F> =None;const 傔:乻=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亍{伄,体,俬,}#[derive(Clone,Copy)]struct 佗{乸:Z,亏:F,仦:F,仵:亍,乃:O,}const
僌:乻=1000.0;const 傟:伥=50;const 傾:乻=4000.0;const 傽:M<佗> =Some(佗{乸:100,亏:2,仦:2,仵:亍::伄,乃:true,});const 僎:M<(C,F)> =Some((15,99));const 僇:F=12*佐;const 僞:F=3*佐;const
僀:F=56*佐;const 僫:M<C> =None;const 傏:F=F::MAX;const 僥:(F,F)=(7,8);const 僠:Q=300*佐 as Q;const 僝:F=2;const 僡:(F,F)=(侍+2,2*俵);const 僢:M<[C;伃]> =None;const
傎:乻=0.75;const 储:M<Z> =Some(6);const 傦:O=false;const 傥:C=10;const 傧:Z=6;#[derive(Clone,Copy)]struct 乛{乞:M<习>,丹:M<习>,乖:M<习>,互:Q,}#[derive(Default)]struct
余{丆:J<L>,伊:F,亟:Q,丠:F,两:F,倚:F,亻:F,业:M<C>,义:O,偱:O,佁:F,}#[derive(Clone)]struct 乾{丆:J<L>,伲:C,}struct 亩{丆:J<L>,両:I,first:M<Q>,丏:M<J<乾>>,}type 仾=HashMap<Q,C,BuildHasherDefault<侐>>;struct
企{丂:F,乊:O,丐:乛,亟:Q,休:仾,仧:M<J<乂>>,使:O,乘:M<伧>,伌:(F,F),亴:J<(F,C)>,佉:M<[C;伃]>,}const 僱:C=0;const 僛:C=25;const 傉:O=true;const 傈:O=false;const 傇:M<K> =None;fn
亴(j:&I,丂:F)->J<(F,C)>{j.丅(1-丂).iter().filter_map(|一|{j.仫(一).map(|(_,七)|(一,10*C::from(七)))}).collect()}fn 兼(亴:&[(F,C)],両:&I,丂:F)->C{let(丣,丑)=(両.丙(丂),両.丁(1-丂));亴.iter().filter(|&&(一,_)|丣.test(一)||!丑.test(一)).map(|&(_,丌)|丌).sum()}fn
儒(j:&I,丠:&[乾],万:&mut Vec<乂>){let 仦=丠.iter().map(|乏|乏.丆.as_slice());儓(j,仦,(傉,傈,傇),万,);}fn 儓<'a>(j:&I,仦:impl Iterator<Item=&'a[L]>,(乧,且,七):(O,O,M<K>),万:&mut
Vec<乂>,){let 丂=j.丟();let 乁=j.丁(丂);let mut 伶=G::P;for 乏 in 仦{for 丘 in 乏{if let L::井{x,y,..}|L::亨{x,y,..}=*丘{let 一=F::from(y)*Y+F::from(x);if 乁.test(一){伶|=G::一(一);}}}}if
伶.is_empty(){return;}let 乃=j.仞()&乁;let 三=j.三(丂);let 做=|丘:L,万:&mut Vec<乂>|{if!万.iter().any(|a|a.丆()==[丘]){万.push(乂::仿(丘));}};if 乧&&三>=亶&&j.丸().伭(){let mut
丕=伶;if 且{丕|=伶.且();}for 一 in(丕&乃).不(j.map().丫).iter(){let(x,y)=亚(一);做(L::些{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.丸().亯()){if 三>=10*C::from(七){for 一
in(伶&乃).iter(){let(x,y)=亚(一);做(L::井{七,x,y},万);}}}}fn 侟(j:&mut I,丆:&[L])->O{丆.iter().all(|&丘|j.乔(丘))}fn 亢(丆:&[L])->Q{let mut hash:Q=0xcbf29ce484222325;for
丘 in 丆{let(云,a,b,c)=match*丘{L::亨{並,x,y}=>(1,Q::from(並),x,y),L::井{七,x,y}=>(2,Q::from(七),x,y),L::亷{x,y}=>(3,0,x,y),L::些{x,y}=>(4,0,x,y),};let 产=云|a<<8|Q::from(b)<<40|Q::from(c)<<48;hash=(hash^产).wrapping_mul(0x0100000001b3);}hash}fn
供(両:&I,乏:&[L])->I{侄(&侜(両),乏)}fn 侜(両:&I)->I{let mut 丄=両.clone();丄.佧();丄}fn 侄(与:&I,乏:&[L])->I{let mut 丄=与.clone();for&丘 in 乏{丄.乔(丘);}丄.佧();丄}fn 仟(j:&I)->M<J<L>>{let
丂=j.丟();let 世=U[1-丂];let 伣=|丿:&I|丿.丝()==Some(乡::于(丂));for 一 in j.交().iter(){if j.map().乗(一,世)!=1{continue;}let Some((並,_))=j.仫(一)else{continue;};let(x,y)=亚(世);let
丘=L::亨{並,x,y};let mut 丿=j.clone();if 丿.乔(丘)&&伣(&丿){return Some(vec![丘]);}}let 乕=侣(j,世,j.三(丂))?;let mut 丿=j.clone();(侟(&mut 丿,&乕.丆)&&伣(&丿)).then_some(乕.丆)}fn
写(j:&I,q:F,乱:C)->O{let 丌=倡(j,q,j.丅(q),U[1-q]);丌!=乴&&j.三(q)+乱*j.丢(q)>=丌}fn 偲(j:&I)->O{let 丂=j.丟();{return false;}}impl 企{fn 倒(&self,両:&I)->O{self.使&&両.丝()!=Some(乡::于(self.丂))&&!写(両,self.丂,僱)}fn
争(&self)->O{self.亟>=self.丐.互||self.丐.乞.is_some_and(|t|习::now()>=t)}fn 业(&mut self,両:&I,丠:&[乾],仛:C)->C{self.亟+=1;self.佅(両,丠,仛)}fn 佅(&self,両:&I,丠:&[乾],仛:C)->C{let
l=self;if 両.丝()==Some(乡::于(l.丂)){return 仄;}let 仉=l.仉(両);if 丠.is_empty(){return l.下(両).saturating_add(仉);}let 仛=仛.saturating_sub(仉);let mut 仯=C::MAX;let
与=侜(両);for 乏 in 丠{仯=仯.min(l.下(&侄(&与,&乏.丆)));if 仯<=仛{break;}}仯.saturating_add(仉)}fn 仉(&self,両:&I)->C{if self.亴.is_empty(){return 0;}兼(&self.亴,両,self.丂)*僛/100}fn
下(&self,j:&I)->C{let l=self;let 伆=match&l.佉{Some(乲)=>倯(j,l.丂,乲),None=>儯(j,l.丂),};match&l.乘{Some(乘)if j.丝().is_none()=>伆+乘.侃(j,l.丂),_=>伆,}}fn 佾(&self,中:&I,么:&I)->M<價>{{None}}fn
個(&self,乪:&mut Vec<乂>){if let Some(乘)=&self.乘{for 关 in&乘.佁{乪.push(乂::仗(关.clone()));}}}#[allow(clippy::too_many_arguments)]fn 兲(&mut self,么:&I,伋:C,乪:&[乂],乎:&[(C,F)],乬:&mut[O],丠:&[乾],伎:&mut
仾,侶:O,)->(M<(F,I,C)>,O){let mut 丒=None;let mut 佟=伋;for&(佶,丈)in 乎{if 乬[丈]{continue;}if 侶&&佶!=C::MAX&&佶<=佟-伋{return(丒,true);}if self.争(){return(丒,false);}乬[丈]=true;let
丆=乪[丈].丆();let mut 丄=么.clone();if!侟(&mut 丄,丆)||self.倒(&丄){伎.insert(亢(丆),C::MIN/4);continue;}let 业=self.业(&丄,丠,佟);伎.insert(亢(丆),业-伋);if 业>佟{佟=业;丒=Some((丈,丄,业));}}(丒,false)}fn
伉(&mut self,中:&I,丠:&[乾],仆:&[Q],儙:O)->亩{let l=self;let mut first=None;let mut 么=中.clone();let mut 丆=J::new();let mut 伋=l.业(&么,丠,C::MIN);let mut 伎=仾::default();let
mut 乪=J::new();let mut 乎=J::new();let mut 丞=0usize;while 么.丝().is_none()&&!l.争(){if 丆.is_empty()&&儙{match&l.仧{Some(仧)=>乪.clone_from(仧),None=>{let 侻=if
l.乊{僡}else{僥};侯(&么,&mut 乪,Some(侻));if let Some(乘)=l.乘.as_ref().filter(|g|g.兩){乪.push(乂::仗(乘.上.clone()));}l.個(&mut 乪);l.仧=Some(乪.clone());}}}else{if 丞<傏{儼(&么,&mut
乪);}else{侯(&么,&mut 乪,None);}l.個(&mut 乪);}儒(&么,丠,&mut 乪);let 佾=l.佾(中,&么);乎.clear();for(丈,亪)in 乪.iter().enumerate(){let k=亢(亪.丆());let 佶=伎.get(&k).or(l.休.get(&k)).copied();乎.push((佶.unwrap_or(C::MAX),丈));}let
mut 促=false;if!促{乎.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乬=vec![false;乪.len()];if 丆.is_empty(){for(丈,亪)in 乪.iter().enumerate(){乬[丈]=仆.contains(&亢(亪.丆()));}}let
mut 丒=None;for 侶 in[true,false]{let(丳,再)=l.兲(&么,伋,&乪,&乎,&mut 乬,丠,&mut 伎,侶,);丒=丳;if 丒.is_some()||!再{break;}}let Some((丈,丄,业))=丒 else{break;};if 丆.is_empty(){first=Some(亢(乪[丈].丆()));}丆.extend_from_slice(乪[丈].丆());么=丄;伋=业;丞+=1;}for(k,亡)in
伎{let 值=l.休.entry(k).or_insert(亡);*值=(*值).max(亡);}亩{丆,両:么,first,丏:None,}}fn 仦(&self,丄:&I)->J<J<L>>{let mut 万=J::new();if 丄.丝().is_some(){return 万;}let
乊=丄.丟();let 三=丄.三(乊);if let Some(乕)=侣(丄,U[self.丂],三){万.push(乕.丆);}for 丮 in 倧(丄,侍+僟,三,僞){万.push(丮.丆);}let mut 倷=J::new();兀(丄,&mut 倷);万.push(倷);let mut 丑=企{丂:乊,乊:true,丐:乛{互:僠,..self.丐},亟:0,休:仾::default(),仧:None,使:false,乘:None,伌:(0,0),亴:J::new(),佉:None,};let
上=丑.伉(丄,&[],&[],true);let mut 仆:J<Q> =上.first.into_iter().collect();万.push(上.丆);let mut 伊=1;while 伊<僝&&!仆.is_empty(){伊+=1;丑.亟=0;let 上=丑.伉(丄,&[],&仆,true);万.push(上.丆);let
Some(first)=上.first else{break};仆.push(first);}if let Some(乲)=僢{丑.亟=0;丑.佉=Some(乲);let 上=丑.伉(丄,&[],&[],true);万.push(上.丆);}万.retain(|丆|!丆.is_empty());万}fn
倌(&self,両:&I)->J<乾>{let 与=侜(両);let 伆={self.下(&侄(&与,&[]))};self.仦(&与).into_iter().map(|丆|{let 伲=self.下(&侄(&与,&丆))-伆;乾{丆,伲}}).collect()}fn 亻(&mut self,中:&I,亪:&乂,丠:&[乾])->M<亩>{let
mut 丱=中.clone();if!侟(&mut 丱,亪.丆())||self.倒(&丱){return None;}self.亟+=1;let 之=self.伉(&丱,丠,&[],false);let mut 丆=亪.丆().to_vec();丆.extend_from_slice(&之.丆);Some(亩{丆,両:之.両,first:Some(亢(亪.丆())),丏:None,})}fn
伷(&self,上:&亩,丠:&[乾])->C{let 业=self.佅(&上.両,丠,C::MIN);match&上.丏{Some(丏)if!丏.is_empty()=>业.min(self.佅(&上.両,丏,C::MIN)),_=>业,}}}impl 企{fn 儧(&mut self,两:&[亩],乑:&[M<C>],丠:&[乾],(乹,亊):(M<F>,F),丐:乛,义:&mut
亅,)->M<F>{let 乹=乹?;let 内=|丈:F|乑[丈].unwrap_or(C::MIN);let mut 乎:J<F> =(0..两.len()).collect();乎.sort_by_key(|&丈|伦(内(丈)));let mut 亏:J<F> =乎.into_iter().take(亊).collect();if!亏.contains(&乹){亏.push(乹);}let
mut 亭:J<J<I>> =J::new();for&丈 in&亏{let 上=&两[丈];let mut 偯=J::new();if 上.両.丝().is_none(){let mut 丰:J<&[L]> =J::new();let 丏=上.丏.iter().flatten();for 乏 in
丠.iter().chain(丏){if!丰.contains(&乏.丆.as_slice()){丰.push(&乏.丆);偯.push(供(&上.両,&乏.丆));}}}亭.push(偯);}let 乚:F=亭.iter().map(J::len).sum();self.伌=(亏.len(),乚);let
mut 丧=乚;let mut 丒:M<(C,O,F)> =None;for(乯,&丈)in 亏.iter().enumerate(){let mut 乖=if 亭[乯].is_empty(){self.伷(&两[丈],丠)}else{C::MAX};for 仵 in&亭[乯]{let 下=self.兓(仵,丐,丧,义);丧-=1;乖=乖.min(下);}let
亢=(乖,丈==乹,伦(乯));let 価=丒.is_none_or(|(d,t,r)|亢>(d,t,伦(r)));if 価{丒=Some((乖,丈==乹,乯));}}丒.map(|(_,_,乯)|亏[乯])}fn 兓(&self,j:&I,丐:乛,丧:F,义:&mut 亅,)->C{if j.丝().is_some(){return
self.下(j);}let 乸=丧.max(1);let 伖=match 丐.乖{Some(乖)=>{let 乮=习::now();let 仺=乖.saturating_duration_since(乮).div_f64(乸 as 乻);乛{乞:Some(乮+仺.mul_f64(0.6)),丹:Some(乮+仺),乖:None,互:Q::MAX,}}None=>乛{乞:None,丹:None,乖:None,互:(丐.互/乸
as Q).max(1),},};let 个=俔(j,伖,义,None,(None,None));个.业.unwrap_or_else(||self.下(j))}}fn 入(乑:&[M<C>],俈:&[O],(买,丈):(C,F),丯:C,mut 佳:impl FnMut(F)->C,)->M<F>{let
mut 伈=(佳(丈),丈);for(丛,业)in 乑.iter().enumerate(){let 佢=业.is_some_and(|业|业>=买.saturating_sub(丯));if 丛==丈||!佢||!俈[丛]{continue;}let 下=佳(丛);if 下>伈.0{伈=(下,丛);}}(伈.1!=丈).then_some(伈.1)}fn
兕(丐:乛,乸:Z)->乛{let 乮=习::now();let 佺=乻::from(乸)/100.0;let 丮=|t:习|乮+t.saturating_duration_since(乮).mul_f64(佺);乛{乞:丐.乞.map(丮),丹:丐.丹.map(丮),乖:None,互:(伥::from(丐.互)*伥::from(乸)/100).max(1)as
Q,}}impl 企{fn 兦(&self,两:&[亩],乑:&[M<C>],丠:&[乾],(买,丈):(C,F),(丯,仯):(C,F),)->M<F>{let l=self;let 佳=|上:&亩|{if 上.両.丝()==Some(乡::于(l.丂)){return 仄;}let 仉=l.仉(&上.両);let
丏=上.丏.as_deref().unwrap_or(&[]);let mut 仭:J<C> =丠.iter().chain(丏).map(|乏|l.下(&供(&上.両,&乏.丆))).collect();if 仭.is_empty(){return l.下(&上.両).saturating_add(仉);}仭.sort_unstable();仭.truncate(仯.max(1));let
传:C=仭.iter().fold(0i64,|a,&v|a.saturating_add(v));(传/仭.len()as C).saturating_add(仉)};let 俈:J<O> =两.iter().map(|上|上.丏.is_some()).collect();入(乑,&俈,(买,丈),丯,|i|佳(&两[i]))}fn
兖(&self,两:&[亩],乑:&[M<C>],丠:&[乾],(乹,乭):(M<F>,佗),(亼,义):(乛,&mut 亅),)->M<F>{let 乹=乹?;let 仡=Duration::from_secs_f64(傾/1e6*來().min(100.0),);let 亼=乛{丹:亼.丹.map(|丹|丹.checked_sub(仡).unwrap_or(丹)),..亼};let
云=if 乭.仵==亍::体{亍::体}else{亍::伄};let mut 乎:J<F> =(0..两.len()).filter(|&丈|丈!=乹&&乑[丈].is_some()).collect();乎.sort_by_key(|&丈|伦(乑[丈]));let 亏:J<F> =std::iter::once(乹).chain(乎).take(乭.亏.max(1)).collect();let
mut 亭:J<J<I>> =J::new();for&丈 in&亏{let 上=&两[丈];let mut 什:J<(C,I)> =J::new();if 上.両.丝().is_none(){let mut 丰:J<&[L]> =J::new();let 丏=上.丏.iter().flatten();for
乏 in 丠.iter().chain(丏){if!丰.contains(&乏.丆.as_slice()){丰.push(&乏.丆);let 丱=供(&上.両,&乏.丆);什.push((self.下(&丱),丱));}}}什.sort_by_key(|(伲,_)|*伲);什.truncate(乭.仦.max(1));亭.push(什.into_iter().map(|(_,丱)|丱).collect());}let
乚:F=亭.iter().map(J::len).sum();let 冫=if 乭.乃{伥::from(亼.互)*傟/100}else{伥::from(亼.互)*伥::from(100-乭.乸.min(100))/100};let 兝=Duration::from_secs_f64(僌/1e6*來().min(100.0),);let
儭=(冫/乚.max(1)as 伥).max(1)as Q;let mut 丧=乚;let mut 丒:M<(C,O,F)> =None;for(乯,&丈)in 亏.iter().enumerate(){let mut 乖=if 亭[乯].is_empty(){self.伷(&两[丈],丠)}else{C::MAX};let
倴=|丧:F|match 亼.丹{Some(丹)if 乭.乃=>{丹.saturating_duration_since(习::now()).div_f64(丧.max(1)as 乻)>=兝}_=>true,};let mut 云=云;let mut 倛=true;if 乭.乃&&云==亍::伄&&!亭[乯].is_empty()&&!倴(丧){if
乭.仵==亍::俬{云=亍::体;}else if 乯==0{return None;}else{丧-=亭[乯].len();continue;}}for 仵 in&亭[乯]{if 亼.丹.is_some_and(|丹|习::now()>=丹){return 丒.map(|(_,_,乯)|亏[乯]);}if
云==亍::伄&&!倴(丧){倛=false;丧-=1;continue;}let mut 伖=乛{乞:None,丹:None,乖:None,互:儭,};if let Some(丹)=亼.丹{let 乮=习::now();let 仺=丹.saturating_duration_since(乮).div_f64(丧.max(1)as
乻);let 乞=if 云==亍::伄{0.6}else{0.9};伖.乞=Some(乮+仺.mul_f64(乞));伖.丹=Some(乮+仺);伖.互=Q::MAX;}let 下=self.兔(仵,云,伖,义);丧-=1;乖=乖.min(下);}if!倛{if 乯==0{return None;}continue;}let
亢=(乖,丈==乹,伦(乯));let 価=丒.is_none_or(|(d,t,r)|亢>(d,t,伦(r)));if 価{丒=Some((乖,丈==乹,乯));}}丒.map(|(_,_,乯)|亏[乯])}fn 兔(&self,j:&I,云:亍,丐:乛,义:&mut 亅)->C{if j.丝().is_some(){return
self.下(j);}match 云{亍::伄=>{let 个=俔(j,丐,义,None,(None,None));个.业.unwrap_or_else(||self.下(j))}亍::体|亍::俬=>{if 仟(j).is_some(){return 仄;}let mut 主=企{丂:self.丂,乊:false,丐,亟:0,休:仾::default(),仧:None,使:偲(j),乘:None,伌:(0,0),亴:J::new(),佉:None,};let
上=主.伉(j,&[],&[],true);主.佅(&上.両,&[],C::MIN)}}}}fn 偃(两:&[亩],両:&I)->M<J<乾>>{两.iter().find(|p|p.丏.is_some()&&p.両.冄(両)).and_then(|p|p.丏.clone())}fn 养(丳:&[乾],丠:&mut
Vec<乾>)->O{let 久:J<_> =丠.iter().map(|r|r.丆.clone()).collect();for 乏 in 丳{if 丠.iter().any(|r|r.丆==乏.丆){continue;}丠.push(乏.clone());}丠.sort_by_key(|乏|乏.伲);丠.truncate(僇);丠.iter().map(|r|&r.丆).ne(&久)}fn
俓(j:&I,丐:乛,义:&mut 亅)->余{偷(j,丐,义,None)}fn 偷(j:&I,丐:乛,义:&mut 亅,乘:M<伧>,)->余{let 偿=兊(j.乀());let 争=(備!=0&&倱(j.乀())&&仟(j).is_none()).then(||冓(j)).filter(|(_,丩)|!丩.is_empty());let
乓=争.as_ref().map_or(j,|(丱,_)|丱);let 偦=(僭!=0&&倱(j.乀())&&仟(乓).is_none()).then(||冇(乓)).filter(|(_,丅)|!丅.is_empty());let 乓=偦.as_ref().map_or(乓,|(丱,_)|丱);let
偀=(偿&&傳!=0&&仟(乓).is_none()).then(||兌(乓)).filter(|(_,丩)|!丩.is_empty());let 伆=偀.as_ref().map_or(乓,|(丱,_)|丱);let mut 个=俔(伆,丐,义,乘,(俧,傽));if let Some((_,丩))=偀{个.丆.splice(0..0,丩);}if
let Some((_,丅))=偦{个.丆.splice(0..0,丅);}if let Some((_,丩))=争{个.丆.splice(0..0,丩);}if 偿&&false{个.丆=冦(j,&个.丆);}个}fn 俔(j:&I,丐:乛,义:&mut 亅,乘:M<伧>,(乖,乭):(M<F>,M<佗>),)->余{let
丂=j.丟();let mut 个=余::default();if j.丝().is_some(){return 个;}if let Some(丆)=仟(j){个.丆=丆;个.业=Some(仄);return 个;}let 串=|乸:乻|match(丐.乞,丐.丹){(Some(乞),Some(丹))=>Some(乞+(丹-乞).mul_f64(乸)),_=>None,};if
储.is_some_and(|与|j.乀()>=与){义.両();}if 义.其(j){let 丆=义.与(j,串(0.4));let 儖=丆.iter().any(|丘|{matches!(丘,L::井{..}|L::亷{..}|L::些{..})});let 亐=傦&&!儖&&j.乀()>=傧&&j.三(丂)>=傥;if!亐{个.义=true;个.丆=丆;return
个;}义.両();}let 亼=丐;let 丐=乭.filter(|乭|!乭.乃).map_or(丐,|乭|兕(丐,乭.乸));let 串=|乸:乻|match(丐.乞,丐.丹){(Some(乞),Some(丹))=>Some(乞+(丹-乞).mul_f64(乸)),_=>None,};let mut
主=企{丂,乊:false,丐:乛{乞:串(傎),..丐},亟:0,休:仾::default(),仧:None,使:偲(j),乘,伌:(0,0),亴:{亴(j,丂)},佉:None,};let mut 丠=J::new();let mut 两:J<亩> =J::new();let mut 仆=J::new();let
mut 佩=false;let mut 亻:J<乂> =J::new();let mut 克:M<C> =None;let mut 乓=主.乘.as_ref().filter(|g|g.乓).map(|g|乂::仗(g.上.clone()));while 个.伊<僀&&(两.is_empty()||!主.争()){let
俏=match 乓.take(){Some(亪)=>主.亻(j,&亪,&丠),None=>None,};let 上=if let Some(上)=俏{上}else if 佩{let Some(亪)=亻.pop()else{break;};match 主.亻(j,&亪,&丠){Some(上)=>上,None=>continue,}}else{主.伉(j,&丠,&仆,true)};个.伊+=1;let
俇=两.iter().any(|p|p.丆==上.丆);let first=上.first;let 俐=主.争();let mut 上=上;let mut 偌=false;let 况=match(僫,克){(Some(仡),Some(买))=>{let 仛=买.saturating_sub(仡);!俐&&!俇&&主.佅(&上.両,&丠,仛)<=仛}_=>false,};if!俐&&!俇&&!况{let
丳=偃(&两,&上.両).unwrap_or_else(||主.倌(&上.両));偌=养(&丳,&mut 丠);上.丏=Some(丳);}if!俇{两.push(上);}if 俐{break;}if!偌&&!佩{match first{Some(first)=>仆.push(first),None=>{佩=true;亻=主.仧.clone().unwrap_or_default();亻.retain(|a|!仆.contains(&亢(a.丆())));let
佾=主.佾(j,j);let 亡=|a:&乂|{主.休.get(&亢(a.丆())).copied().unwrap_or(C::MIN)};let mut 促=false;if!促{亻.sort_by_key(亡);}}}}}let 儮=!主.争();个.亻=F::from(佩);个.亟=主.亟;个.丠=丠.len();个.两=两.len();let
侵=||丐.丹.is_some_and(|t|习::now()>=t);let mut 乑:J<M<C>> =vec![None;两.len()];for 丈 in(0..两.len()).rev(){if 丈+1<两.len()&&侵(){break;}乑[丈]=Some(主.伷(&两[丈],&丠));}let
价=|乑:&[M<C>]|{let mut 丒:M<(C,F)> =None;for(丈,业)in 乑.iter().enumerate().rev(){if let Some(业)=*业{if 丒.is_none_or(|(买,_)|业>买){丒=Some((业,丈));}}}丒};let mut
丒=价(&乑);主.丐.乞=丐.丹;while let Some((_,丈))=丒{if 两[丈].丏.is_some()||侵(){break;}let 丳=偃(&两,&两[丈].両).unwrap_or_else(||主.倌(&两[丈].両));两[丈].丏=Some(丳);个.倚+=1;乑[丈]=Some(主.伷(&两[丈],&丠));丒=价(&乑);}if
let(Some((丯,仯)),Some((买,丈)))=(僎,丒){if!侵(){if let Some(丛)=主.兦(&两,&乑,&丠,(买,丈),(丯,仯)){丒=Some((乑[丛].unwrap_or(C::MIN),丛));}}}if let Some(乭)=乭.filter(|乭|!乭.乃||儮){let
乹=丒.map(|(_,丈)|丈);let 伈=主.兖(&两,&乑,&丠,(乹,乭),(亼,义));if let Some(丈)=伈{丒=Some((乑[丈].unwrap_or(C::MIN),丈));}}else if let Some(亊)=乖{let 俏=习::now();for(丈,业)in
乑.iter_mut().enumerate(){业.get_or_insert_with(||主.伷(&两[丈],&丠));}丒=价(&乑);let 乹=丒.map(|(_,丈)|丈);let 侧=主.儧(&两,&乑,&丠,(乹,亊),丐,义);if let Some(丈)=侧{丒=Some((乑[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乀(),主.伌.0,主.伌.1,K::from(侧.is_some()&&侧!=乹),俏.elapsed
().as_secs_f64()*1000.0);}个.业=丒.map(|(业,_)|业);if let Some((_,丈))=丒{个.偱=主.乘.as_ref().is_some_and(|g|!g.上.is_empty()&&两[丈].丆.starts_with(&g.上));个.佁=主.乘.as_ref().map_or(0,|g|{g.佁.iter().filter(|p|p.iter().all(|c|两[丈].丆.contains(c))).count()});let
mut 九=j.clone();for&丘 in&两[丈].丆{if 九.乔(丘){个.丆.push(丘);}}}个}fn 兵(丐:&dyn Fn(习,Z)->乛,mut 义:亅,侴:impl BufRead,佹:impl Write,)->Result<(),乩>{let mut 冀=俸::default();乱(侴,佹,|伓,亦,与,乓|match
I::read(伓,亦,亜::例,与){Ok(j)=>{let 亁=乘(&j,&mut 冀);let 个=match 亁{Some(乘)=>{偷(&j,丐(乓,与),&mut 义,Some(乘))}None=>俓(&j,丐(乓,与),&mut 义),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",与,个.伊,个.亟,个.丠,个.倚,个.亻,K::from(个.偱),个.佁,乓.elapsed());儈(&个.丆)}Err(仴)=>{eprintln!("plan: cannot read the input: {}"
,仴);"WAIT".to_string()}},)}#[derive(Default)]struct 俸{凅:BTreeMap<Z,F>,}struct 伧{上:J<L>,兩:O,乓:O,佁:J<J<L>>,全:J<(F,C,C)>,偛:C,}impl 伧{fn 侃(&self,j:&I,q:F)->C{if
self.偛==0{return 0;}let(乁,丑)=(j.丁(q),j.丁(1-q));let mut 乚=0;for&(一,下,伽)in&self.全{乚+=if 乁.test(一){下}else if 丑.test(一){-下}else{伽};}self.偛*乚/4}}fn 乘(j:&I,丠:&mut
俸)->M<伧>{let 乮=j.乀();{return None;}}const 傶:F=8;enum 傌{凂,}struct 僿{q:F,d:[K;T],乷:G,伐:G,乿:傌,凄:O,三:C,}const 傊:乻=45.0;const 傞:乻=800.0;const 倂:乻=1.0;const
僬:乻=0.7;fn 丐(乓:习,与:Z)->乛{if let Some(互)=净("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乛{乞:None,丹:None,乖:None,互,};}let
俓=if 与==1{倂.min(10.0)}else{倂};let 伟=(來()*俓).min(100.0);let 兣=if 与==1{傞}else{傊};let 丬=Duration::from_secs_f64(兣/1000.0*伟);let 乖=俧.map(|_|{let 伟=來().min(100.0);乓+Duration::from_secs_f64(傔/1000.0*伟)});乛{乞:Some(乓+丬.mul_f64(僬)),丹:Some(乓+丬),乖,互:Q::MAX,}}const
僖:F=8;const 僐:付=付{丕:2,丢:0,三:1,丮:1,乷:2,佌:2,为:4,仼:1,乫:0,侠:false,乎:僗,};const 僜:Z=0;const 僗:五=五::侏{仇:6};const 僕:K=K::MAX;const 僒:C=1;const 僻:仱=仱::信;const 僓:C=16;const
僑:C=0;const 僔:F=32;fn 义()->亅{兮(僔)}fn 兮(亊:F)->亅{let 亳=仙::伂{乱:僖,亊,乄:僐,佼:僜,};let 丼=僨.iter().map(|&乣|临{佽:僕,今:僒,佬:僓,作:僑,..乣}).collect();亅::丽(亳,丼,临::佚).冾(僻)}fn
main(){let 冕=io::stdin();let 冖=io::stdout();if let Err(仴)=兵(&丐,义(),冕.lock(),冖.lock()){eprintln!("plan: {}",仴);std::process::exit(1);}}const 僼:&str="CG_TIME_SCALE";fn
來()->乻{共(净(僼).ok().as_deref())}fn 共(下:M<&str>)->乻{下.and_then(|亦|亦.trim().parse::<乻>().ok()).filter(|伟|伟.is_finite()&&*伟>0.0).unwrap_or(1.0)}const _:()=assert!(傝==16);const
傝:F=16;const 傍:乻=0.4;const 僈:K=4;#[derive(Clone,Copy)]struct 伬{乫:G,候:G,伺:G,}impl 伬{fn 令(j:&I)->伬{let(a,伱)=偖(j,U[0]);let(b,佦)=偖(j,U[1]);let 乚=a[U[1]];let
侷=伱[U[1]];let mut 乨=伬{乫:G::P,候:G::P,伺:G::P,};for 一 in j.map().丗.iter(){if 伱[一]==K::MAX||佦[一]==K::MAX{continue;}if 伱[一].abs_diff(佦[一])<=1{乨.候.丨(一);}if 伱[一].abs_diff(佦[一])<=僈{乨.伺.丨(一);}let
兪=住::from(伱[一])+住::from(佦[一])==住::from(侷);if 乚>0.0&&兪&&一!=U[0]&&一!=U[1]&&a[一]*b[一]/乚>=傍{乨.乫.丨(一);}}乨}fn 佴(&self)->G{self.乫&self.伺}}fn 冘(j:&I,冑:G)->[K;T]{let
丗=j.map().丗;let mut 万=[K::MAX;T];let mut 亥=冑&丗;let mut 亁=亥;let mut 东=0u8;while!亁.is_empty(){for 一 in 亁.iter(){万[一]=东;}let 丄=(亁.且()&丗).不(亥);亥|=丄;亁=丄;东=东.saturating_add(1);}万}fn
偖(j:&I,专:F)->([乻;T],[K;T]){let 乜=冘(j,G::一(专));let mut 乎:J<F> =j.map().丗.iter().filter(|&c|乜[c]!=K::MAX).collect();乎.sort_by_key(|&c|乜[c]);let mut 丶=[0.0;T];丶[专]=1.0;for
一 in 乎{if 一==专{continue;}let 丵=G::一(一).且()&j.map().丗;丶[一]=丵.iter().filter(|&n|乜[n]!=K::MAX&&乜[n]+1==乜[一]).map(|n|丶[n]).sum();}(丶,乜)}const Y:F=12;const
T:F=Y*Y;const 二:F=4*Y;const 亹:Q=(1<<二)-1;const 佑:Q=1|1<<12|1<<24|1<<36;const 侌:Q=佑<<11;const 俽:Q=(1<<Y)-1;static 傅:[[Q;3];T]=儊();const fn 儊()->[[Q;3];T]{let
mut 側=[[0u64;3];T];let mut 一=0;while 一<T{let(x,y)=(一%Y,一/Y);let mut 丄=[F::MAX;4];if y>0{丄[0]=一-Y;}if y+1<Y{丄[1]=一+Y;}if x>0{丄[2]=一-1;}if x+1<Y{丄[3]=一+1;}let
mut i=0;while i<4{if 丄[i]!=F::MAX{側[一][丄[i]/二]|=1<<(丄[i]%二);}i+=1;}一+=1;}側}#[derive(Clone,Copy,Debug,PartialEq)]struct G([Q;3]);impl G{const P:G=G([0;3]);const
傄:G=G([亹;3]);#[inline]fn 一(一:F)->G{let mut 乵=G::P;乵.丨(一);乵}#[inline]fn 丵(一:F)->G{G(傅[一])}#[inline]fn test(self,一:F)->O{(self.0[一/二]>>(一%二))&1!=0}#[inline]fn
丨(&mut self,一:F){self.0[一/二]|=1<<(一%二);}#[inline]fn clear(&mut self,一:F){self.0[一/二]&=!(1<<(一%二));}#[inline]fn is_empty(self)->O{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
仁(self)->[Q;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 不(self,丛:G)->G{G([self.0[0]&!丛.0[0],self.0[1]&!丛.0[1],self.0[2]&!丛.0[2],])}#[inline]fn
iter(self)->侊{侊{侺:self.0,串:0,}}#[inline]fn 佈(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俽)<<(二-Y)),(b>>Y)|((c&俽)<<(二-Y)),c>>Y,])}#[inline]fn 佇(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亹,((b<<Y)&亹)|(a>>(二-Y)),((c<<Y)&亹)|(b>>(二-Y)),])}#[inline]fn
俉(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侌&亹,(b>>1)&!侌&亹,(c>>1)&!侌&亹,])}#[inline]fn 俊(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佑&亹,(b<<1)&!佑&亹,(c<<1)&!佑&亹,])}#[inline]fn
且(self)->G{let l=self;l.佈()|l.佇()|l.俉()|l.俊()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丛:G)->G{G([self.0[0]&丛.0[0],self.0[1]&丛.0[1],self.0[2]&丛.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丛:G)->G{G([self.0[0]|丛.0[0],self.0[1]|丛.0[1],self.0[2]|丛.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丛:G){*self=*self|丛;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::傄.不(self)}}struct 侊{侺:[Q;3],串:F,}impl Iterator for 侊{type Item=F;#[inline]fn
next(&mut self)->M<F>{let l=self;while l.串<3{let 佲=l.侺[l.串];if 佲!=0{l.侺[l.串]=佲&(佲-1);return Some(l.串*二+佲.trailing_zeros()as F);}l.串+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{亨{並:Z,x:K,y:K},井{七:K,x:K,y:K},亷{x:K,y:K},些{x:K,y:K},}impl L{fn 冤(&self)->乩{match*self{L::亨{並,x,y}=>format!("MOVE {} {x} {y}",並),L::井{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亷{x,y}=>format!("BUILD MINE {x} {y}"),L::些{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
儈(丆:&[L])->乩{if 丆.is_empty(){return "WAIT".to_string();}let mut 乇=乩::with_capacity(16*丆.len());for(丈,丘)in 丆.iter().enumerate(){if 丈>0{乇.push(';');}乇.push_str(&丘.冤());}乇}#[derive(Clone,Copy,PartialEq,Default)]enum
亜{佛,凃,儅,#[default]例,}impl 亜{fn 亯(self)->K{match self{亜::佛=>1,_=>3,}}fn 佝(self)->O{matches!(self,亜::儅|亜::例)}fn 伭(self)->O{self==亜::例}}const 亝:K=K::MAX;struct
仃{乺:G,丗:G,丫:G,乗:Box<[K]>,且:[[[K;4];T];2],}thread_local!{static 傼:RefCell<M<Arc<仃>>> =const{RefCell::new(None)};}impl 仃{fn 册(乺:G,丫:G)->Arc<仃>{傼.with(|仍|{let
mut 仍=仍.borrow_mut();if let Some(优)=仍.as_ref(){if 优.乺==乺&&优.丫==丫{return Arc::clone(优);}}let 优=Arc::new(仃::你(乺,丫));*仍=Some(Arc::clone(&优));优})}fn 你(乺:G,丫:G)->仃{let
丗=!乺;const 僮:[[(仂,仂);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 且=[[[亝;4];T];2];for(q,丞)in 僮.iter().enumerate(){for 一 in
丗.iter(){let(x,y)=((一%Y)as 仂,(一/Y)as 仂);let mut 丶=0;for&(侨,侩)in 丞{let(伾,伿)=(x+侨,y+侩);if(0..Y as 仂).contains(&伾)&&(0..Y as 仂).contains(&伿){let 丄=伿 as F*Y+伾
as F;if 丗.test(丄){且[q][一][丶]=丄 as K;丶+=1;}}}}}let mut 乗=vec![亝;T*T].into_boxed_slice();let mut 係=[0u8;T];for 专 in 丗.iter(){let 仨=&mut 乗[专*T..(专+1)*T];仨[专]=0;係[0]=专
as K;let(mut 侰,mut 俒)=(0,1);while 侰<俒{let 一=係[侰]as F;侰+=1;for&丄 in&且[0][一]{if 丄!=亝&&仨[丄 as F]==亝{仨[丄 as F]=仨[一]+1;係[俒]=丄;俒+=1;}}}}仃{乺,丗,丫,乗,且,}}#[inline]fn
乗(&self,专:F,也:F)->K{self.乗[专*T+也]}}const 僆:Z=100;const 亶:C=15;const 儁:[C;3]=[1,4,20];const U:[F;2]=[0,T-1];#[derive(Clone,Copy,PartialEq)]enum 乡{于(F),佔,}enum
事{侖,侕(F),佘(F),}#[derive(Clone)]struct I{map:Arc<仃>,丸:亜,丏:[G;2],丁:[G;2],乁:G,书:G,丅:[G;2],七:[G;3],亰:G,们:[Z;T],三:[C;2],丢:[C;2],丟:F,乀:Z,代:Z,丝:M<乡>,仢:O,伹:[O;2],}impl
I{fn 冄(&self,丛:&I)->O{let l=self;Arc::ptr_eq(&l.map,&丛.map)&&l.丸==丛.丸&&l.丏==丛.丏&&l.丁==丛.丁&&l.乁==丛.乁&&l.书==丛.书&&l.丅==丛.丅&&l.七==丛.七&&l.亰==丛.亰&&l.们==丛.们&&l.三==丛.三&&l.丢==丛.丢&&l.丟==丛.丟&&l.乀==丛.乀&&l.代==丛.代&&l.丝==丛.丝}}fn
允(mut 严:G,丏:G)->G{loop{let 丄=(严|严.且())&丏;if 丄==严{return 严;}严=丄;}}fn 兎(兒:G,一:F)->O{const 僤:[(仂,仂);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
仐=Y as 仂;let(x,y)=((一%Y)as 仂,(一/Y)as 仂);let mut 伸=[false;8];for(俀,&(侨,侩))in 伸.iter_mut().zip(僤.iter()){let(伾,伿)=(x+侨,y+侩);*俀=(0..仐).contains(&伾)&&(0..仐).contains(&伿)&&兒.test((伿*仐+伾)as
F);}let Some(乓)=伸.iter().position(|&俀|!俀)else{return true;};let mut 偢=0;let mut 举=false;let mut 佮=false;for 东 in 1..=8{let 串=(乓+东)%8;if 伸[串]{if!佮{佮=true;举=false;}举|=串%2==0;}else
if 佮{佮=false;偢+=F::from(举);}}偢<=1}fn 倸(严:G,丏:G,一:F)->G{let 丵=G::丵(一);if!(丵&严).is_empty()&&(丵&丏).不(严).is_empty(){严|G::一(一)}else{允(严,丏)}}fn 亠(丏:G,伒:F)->G{if!丏.test(伒){return
G::P;}let mut 严=G::一(伒);loop{let 丄=(严|严.且())&丏;if 丄==严{return 严;}严=丄;}}impl I{fn 丟(&self)->F{self.丟}fn 乀(&self)->Z{self.乀}fn 丝(&self)->M<乡>{self.丝}fn 丸(&self)->亜{self.丸}fn
伙(&self,q:F)->C{let l=self;let 丅=l.丅[q];l.三[q]+10*C::from((丅&l.七[0]).count())+20*C::from((丅&l.七[1]).count())+30*C::from((丅&l.七[2]).count())}fn 三(&self,q:F)->C{self.三[q]}fn
丢(&self,q:F)->C{self.丢[q]}fn 俛(&self,q:F)->F{self.丅[q].count()as F}fn map(&self)->&仃{&self.map}fn 丙(&self,q:F)->G{self.丏[q]}fn 丁(&self,q:F)->G{self.丁[q]}fn
丅(&self,q:F)->G{self.丅[q]}fn 仫(&self,一:F)->M<(Z,K)>{let l=self;(l.丅[0]|l.丅[1]).test(一).then(||(l.们[一],l.侸(一)))}fn 交(&self)->G{self.丅[self.丟]&self.亰}fn
丩(&self)->G{self.乁}fn 乧(&self)->G{self.书}fn 冮(&self,一:F)->M<K>{(一<T&&(self.丅[0]|self.丅[1]).test(一)).then(||self.侸(一))}fn 仒(&self,七:K)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
冔(&mut self,q:F){let l=self;let 冴=l.仢;if l.仢{debug_assert_eq!(l.丁,[亠(l.丏[0],U[0]),亠(l.丏[1],U[1])]);}else{l.丁=[亠(l.丏[0],U[0]),亠(l.丏[1],U[1])];l.仢=true;}let
儤=l.丅[q].不(l.丁[q]);l.俅(儤);if!(冴&&l.伹==[true;2]){l.倝();}debug_assert_eq!(l.丢,[l.佯(0),l.佯(1)]);l.三[q]+=l.丢[q];if l.三[q]<0{l.三[q]=0;l.俅(l.丅[q]);l.伹[q]=false;}l.亰|=l.丅[q];}fn
倝(&mut self){for q in 0..2{self.倜(q);}}fn 倜(&mut self,q:F){self.丢[q]=self.佯(q);self.伹[q]=true;}fn 佯(&self,q:F)->C{let l=self;let 丁=l.丁[q];let 丅=丁&l.丅[q];let
mut 丢=C::from(丁.count())+4*C::from((丁&l.乁).count());for(七,冰)in 儁.iter().enumerate(){丢-=冰*C::from((丅&l.七[七]).count());}丢}fn 佧(&mut self){let l=self;if l.丝.is_some(){return;}if
l.丟==1{if l.乀>=僆{l.丝=Some(match l.伙(0).cmp(&l.伙(1)){保=>乡::于(0),俞=>乡::于(1),俜=>乡::佔,});return;}l.乀+=1;}l.丟=1-l.丟;l.冔(l.丟);}fn 俁(&mut self,丆:&[L]){let l=self;if
l.丝.is_some(){return;}let 侫=l.代;for&丘 in 丆{if l.優(丘,侫){continue;}l.乔(丘);if l.丝.is_some(){return;}}l.佧();}fn 優(&self,丘:L,侫:Z)->O{let l=self;match 丘{L::亨{並,x,y}=>{l.伇(x,y).is_none()||並>=侫||l.倳(l.丟,並).is_none()}L::井{七,x,y}=>{l.伇(x,y).is_none()||七==0||七>l.丸.亯()}L::亷{x,y}|L::些{x,y}=>{l.伇(x,y).is_none()}}
}#[inline]fn 伇(&self,x:K,y:K)->M<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乺.test(y*Y+x)).then_some(y*Y+x)}fn 倳(&self,q:F,並:Z)->M<F>{self.丅[q].iter().find(|&一|self.们[一]==並)}#[inline]fn
侸(&self,一:F)->K{if self.七[0].test(一){1}else if self.七[1].test(一){2}else{3}}fn 伮(&self,乊:F)->G{let 乧=self.书&self.丏[乊];let 丁=self.丁[乊];乧|(丁&(丁&乧).且())}fn
了(&self,q:F,七:K)->G{let l=self;debug_assert!((1..=3).contains(&七));let 乊=1-q;let 丅=l.丅[0]|l.丅[1];let 伵=l.仞();let 冭=match 七{1 if l.丸==亜::佛=>l.七[1]|l.七[2],1=>丅,2=>l.七[1]|l.七[2],_=>G::P,};let
了=伵|l.丏[乊].不(冭);if 七<3{了.不(l.伮(乊))}else{了}}fn 佨(&self,q:F)->[G;3]{let l=self;let 乊=1-q;let 丅=l.丅[0]|l.丅[1];let 伵=l.仞();let 丑=l.丏[乊];let 仑=l.七[1]|l.七[2];let
冶=if l.丸==亜::佛{仑}else{丅};let 伮=l.伮(乊);let 仅=[(伵|丑.不(冶)).不(伮),(伵|丑.不(仑)).不(伮),伵|丑,];debug_assert!((1..=3u8).all(|七|仅[F::from(七)-1]==l.了(q,七)));仅}fn 佡(&self,q:F,七:K,一:F)->O{let
l=self;let 乊=1-q;let 倻=l.丅[0].test(一)||l.丅[1].test(一);let 倗=if l.丏[乊].test(一){let 仑=l.七[1].test(一)||l.七[2].test(一);let 儐=match 七{1 if l.丸==亜::佛=>!仑,1=>!倻,2=>!仑,_=>true,};儐&&(七>=3||!l.儔(乊,一))}else{l.map.丗.test(一)&&!倻&&!l.乁.test(一)&&!l.书.test(一)&&一!=U[0]&&一!=U[1]};debug_assert_eq!(倗,l.了(q,七).test(一));
倗}fn 儔(&self,乊:F,一:F)->O{let l=self;let 伐=|串:F|l.书.test(串)&&l.丁[乊].test(串);l.书.test(一)||(l.丁[乊].test(一)&&l.map.且[0][一].iter().take_while(|&&丄|丄!=亝).any(|&丄|伐(F::from(丄))))}fn
偍(&self,q:F,一:F)->O{let 丁=self.丁[q];丁.test(一)||!(G::丵(一)&丁).is_empty()}fn 似(&self,q:F)->G{self.丁[q]|self.丁[q].且()}fn 仞(&self)->G{let l=self;let 丅=l.丅[0]|l.丅[1];let
兆=G::一(U[0])|G::一(U[1]);l.map.丗.不(丅|l.乁|l.书|兆)}fn 乔(&mut self,丘:L)->O{let l=self;if l.丝.is_some(){return false;}let q=l.丟;let 仝=match 丘{L::井{七,x,y}=>l.冧(q,七,x,y),L::亨{並,x,y}=>l.兡(q,並,x,y),L::亷{x,y}=>l.你(q,true,x,y),L::些{x,y}=>l.你(q,false,x,y),};let
Some(仝)=仝 else{return false;};match 仝{事::侖=>{}事::侕(一)if l.仢=>{l.丁[q]=倸(l.丁[q],l.丏[q],一);}事::佘(一)if l.仢=>{l.丁[q]=倸(l.丁[q],l.丏[q],一);let 丑=l.丁[1-q];l.丁[1-q]=if!丑.test(一){丑}else
if 一!=U[1-q]&&兎(丑,一){丑.不(G::一(一))}else{亠(l.丏[1-q],U[1-q])};}事::侕(_)=>l.丁[q]=亠(l.丏[q],U[q]),事::佘(_)=>{l.丁=[亠(l.丏[0],U[0]),亠(l.丏[1],U[1])];}}debug_assert!(!l.仢||l.丁==[亠(l.丏[0],U[0]),亠(l.丏[1],U[1])]);if
matches!(仝,事::佘(_)){l.倝();}else{l.倜(q);}if!l.丏[0].test(U[0]){l.丝=Some(乡::于(1));}else if!l.丏[1].test(U[1]){l.丝=Some(乡::于(0));}true}fn 俅(&mut self,丕:G){let
l=self;l.丅[0]=l.丅[0].不(丕);l.丅[1]=l.丅[1].不(丕);for 七 in&mut l.七{*七=七.不(丕);}l.亰=l.亰.不(丕);}fn 偵(&mut self,q:F,一:F)->事{let l=self;if(l.丅[0]|l.丅[1]).test(一){l.俅(G::一(一));}debug_assert!(!l.亰.test(一));l.乁.clear(一);l.书.clear(一);let
乊=1-q;if l.丏[乊].test(一){l.丏[乊].clear(一);l.丏[q].丨(一);事::佘(一)}else if l.丏[q].test(一){事::侖}else{l.丏[q].丨(一);事::侕(一)}}fn 冧(&mut self,q:F,七:K,x:K,y:K)->M<事>{let
l=self;if 七==0||七>l.丸.亯(){return None;}let 一=l.伇(x,y)?;let 丌=10*C::from(七);if l.三[q]<丌||!l.偍(q,一)||!l.佡(q,七,一){return None;}let 仝=l.偵(q,一);l.偗(q,七,一,l.代);l.代=l.代.saturating_add(1);l.三[q]-=丌;Some(仝)}fn
偗(&mut self,q:F,七:K,一:F,並:Z){self.丅[q].丨(一);self.七[F::from(七)-1].丨(一);self.们[一]=並;}fn 兡(&mut self,q:F,並:Z,x:K,y:K)->M<事>{let l=self;let 世=l.伇(x,y)?;let
专=l.倳(q,並)?;if!l.亰.test(专){return None;}let 七=l.侸(专);let 丵=l.map.且[q][专];if 丵.contains(&(世 as K))&&!l.佡(q,七,世){return None;}let mut 丒=l.map.乗(专,世);let
mut 伳=None;for&丄 in 丵.iter().take_while(|&&丄|丄!=亝){let 丄=F::from(丄);let 乗=l.map.乗(丄,世);if 乗<丒&&l.佡(q,七,丄){丒=乗;伳=Some(丄);}}let 伳=伳?;let 仝=l.偵(q,伳);l.丅[q].clear(专);l.七[F::from(七)-1].clear(专);l.亰.clear(专);l.偗(q,七,伳,並);Some(仝)}fn
你(&mut self,q:F,乁:O,x:K,y:K)->M<事>{let l=self;let 依=if 乁{l.丸.佝()}else{l.丸.伭()};let 一=l.伇(x,y)?;let 八=l.map.丫.test(一);if!依||l.三[q]<亶||八!=乁||!l.丏[q].test(一)||!l.偍(q,一)||!l.仞().test(一){return
None;}if 乁{l.乁.丨(一);}else{l.书.丨(一);}l.三[q]-=亶;Some(事::侖)}}const 僂:C=1000000000;const 侑:C=0;const 僋:C=1;const 僽:C=2;impl I{fn read(伓:&str,与:&str,丸:亜,乀:Z,)->Result<I,乩>{let
mut 丫=J::new();let mut 乍=伓.lines();let 丶=侦(&mut 乍,"mine spot count")?;for _ in 0..丶{let[x,y]=从(会(&mut 乍,"a mine spot")?,"a mine spot")?;丫.push((佤(x)?,佤(y)?));}倭(乍,"the initial input")?;let
mut 乍=与.lines();let mut 侱=[0i64;4];for(下,乳)in 侱.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[便]=从(会(&mut 乍,乳)?,乳)?;if 便.abs()>僂{return
Err(format!("{}: {} is out of range",乳,便));}*下=便;}let mut 乺=G::P;let mut 丕=[G::P;2];let mut 丁=[G::P;2];for y in 0..Y{let 仨=会(&mut 乍,"a map row")?.trim();if
仨.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,仨));}for(x,佊)in 仨.bytes().enumerate(){let 一=y*Y+x;match 佊{b'#'=>乺.丨(一),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亄=F::from(佊==b'X'||佊==b'x');丕[亄].丨(一);if 佊.is_ascii_uppercase(){丁[亄].丨(一);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佊 as char))}}}}let 儕=侦(&mut
乍,"building count")?;let mut 亖=J::new();for _ in 0..儕{let 从=从(会(&mut 乍,"a building")?,"a building")?;亖.push(从);}let 俛=侦(&mut 乍,"unit count")?;let mut 丅=J::new();for
_ in 0..俛{let 从=从(会(&mut 乍,"a unit")?,"a unit")?;丅.push(从);}倭(乍,"the turn's input")?;let 偒=亖.iter().find(|倓|倓[0]==0&&倓[1]==侑).ok_or("the bot's own HQ is not among the buildings")?;let
倾=侢(偒[2],偒[3],乺)?;let q=U.iter().position(|&伒|伒==倾).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倾))?;let mut 偩=G::P;for(x,y)in 丫{if
乺.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}偩.丨(y*Y+x);}let 侙=|亄:F|if 亄==0{q}else{1-q};let mut j=I{map:仃::册(乺,偩),丸,丏:[G::P;2],丁:[G::P;2],乁:G::P,书:G::P,丅:[G::P;2],七:[G::P;3],亰:G::P,们:[0;T],三:[0;2],丢:[0;2],丟:q,乀,代:1,丝:None,仢:false,伹:[false;2],};for
亄 in 0..2{let 亲=侙(亄);j.丏[亲]=丕[亄];j.丁[亲]=丁[亄];j.三[亲]=侱[2*亄];j.丢[亲]=侱[2*亄+1];}let mut 偏=G::P;for[亲,云,x,y]in 亖{let 亄=偝(亲)?;let 一=侢(x,y,乺)?;if!丕[亄].test(一){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 偏.test(一){return Err(format!("two buildings at ({x}, {y})"));}偏.丨(一);match 云{侑 if
一==U[侙(亄)]=>{}侑=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}僋=>j.乁.丨(一),僽=>j.书.丨(一),_=>return Err(format!("unknown building type {}",云)),}}let
mut 丰=G::P;let mut 佱=0u32;for[亲,並,七,x,y]in 丅{let 亄=偝(亲)?;let 一=侢(x,y,乺)?;if!丕[亄].test(一){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
丰.test(一){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 並=Z::try_from(並).map_err(|_|format!("unit id {} is out of range",並))?;if
丰.iter().any(|丛|j.们[丛]==並){return Err(format!("two units have id {}",並));}丰.丨(一);j.丅[侙(亄)].丨(一);j.七[七 as F-1].丨(一);j.们[一]=並;佱=佱.max(並);}if!丰.is_empty(){j.代=佱.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佱))?;}j.亰=j.丅[q];j.仢=j.丁==[亠(j.丏[0],U[0]),亠(j.丏[1],U[1])];j.伹=[0,1].map(|q|j.
丢[q]==j.佯(q));Ok(j)}}fn 会<'a>(乍:&mut Lines<'a>,乳:&str)->Result<&'a str,乩>{乍.next().ok_or_else(||format!("the text ends before {}",乳))}fn 倭(mut 乍:Lines<'_>,乳:&str)->Result<(),乩>{match
乍.find(|乇|!乇.trim().is_empty()){Some(乇)=>Err(format!("extra text after the end of {}: {:?}",乳,乇)),None=>Ok(()),}}fn 从<const N:F>(乇:&str,乳:&str)->Result<[C;N],乩>{let
mut 仁=乇.split_whitespace();let mut 仭=[0i64;N];for 下 in&mut 仭{let 产=仁.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乳,乇))?;*下=产.parse().map_err(|_|format!("{}: {:?} is not an integer",乳,产))?;}if
仁.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乳,乇));}Ok(仭)}fn 侦(乍:&mut Lines<'_>,乳:&str)->Result<F,乩>{let[丶]=从(会(乍,乳)?,乳)?;F::try_from(丶).ok().filter(|&丶|丶<=T).ok_or_else(||format!("{}: {} is out of range",乳,丶))}fn
佤(下:C)->Result<F,乩>{F::try_from(下).ok().filter(|&下|下<Y).ok_or_else(||format!("coordinate {} is off the map",下))}fn 侢(x:C,y:C,乺:G)->Result<F,乩>{let 一=佤(y)?*Y+佤(x)?;if
乺.test(一){return Err(format!("({x}, {y}) is a void cell"));}Ok(一)}fn 偝(亲:C)->Result<F,乩>{match 亲{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亲)),}}const
傫:C=15;const 働:C=6;const 倄:C=10;const 僦:K=3;const 僷:O=false;const 傰:C=0;const fn 佭(q:F)->F{if q==0{1}else{T-2}}const fn 俙(亃:O,一:F)->F{if 亃{T-1-一}else{一}}fn
冡(亃:O,丕:G)->J<F>{let mut 万:J<F> =丕.iter().collect();if 亃{万.reverse();}万}#[derive(Clone,Copy)]struct 临{乐:C,佣:C,倠:K,侲:C,佬:C,偉:C,佽:K,借:C,倞:C,作:C,伏:C,伡:C,乒:C,伔:C,仪:C,今:C,侁:O,併:O,佭:C,}impl
临{const fn 亃(&self,q:F)->O{if q==1{self.侁}else{self.併}}const 佚:临=临{乐:3,佣:2,倠:12,侲:4,佬:傫,偉:働,佽:僦,借:2,倞:2,作:0,伏:0,伡:0,乒:0,伔:0,仪:0,今:0,侁:僷,併:false,佭:傰,};const
fn 冽(self,伏:C,伡:C,乒:C)->临{临{伏,伡,乒,..self}}const fn 冼(self,伔:C,仪:C)->临{临{伔,仪,..self}}}fn 低(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 乶(j:&I,专:G)->[K;T]{let mut
乜=[K::MAX;T];let 丗=j.map().丗;let mut 乢=专&丗;let mut 丰=乢;let mut d=0u8;while!乢.is_empty(){for 一 in 乢.iter(){乜[一]=d;}let 丄=(乢.且()&丗).不(丰);丰|=丄;乢=丄;d=d.saturating_add(1);}乜}fn
儺(j:&I)->K{let 乜=乶(j,j.丙(0));j.丙(1).iter().map(|一|乜[一]).min().unwrap_or(K::MAX)}struct 仚<'a>{乣:&'a 临,丂:F,丑:[K;T],伢:[K;T],乃:G,举:G,丣:G,丫:G,丅:G,}impl 仚<'_>{fn
丽<'a>(j:&I,乣:&'a 临)->仚<'a>{let 丂=j.丟();let 乁=乶(j,j.丙(丂));let 丑=乶(j,j.丙(1-丂));let 伢=乶(j,G::一(U[1-丂]));let 乃=j.map().丗.不(j.丙(0)|j.丙(1));let mut 举=G::P;for
一 in 乃.iter(){if 乁[一]<=丑[一]{举.丨(一);}}仚{乣,丂,丑,伢,乃,举,丣:j.丙(丂),丫:j.map().丫,丅:j.丅(丂),}}fn 下(&self,一:F)->C{let l=self;let p=l.乣;let 乐=C::from((G::一(一).且()&l.乃).count());let
仇=p.倠;let 佣=C::from(仇)-C::from(l.丑[一].min(仇));let 伒=if p.侲>0{C::from(l.伢[一].min(30))/p.侲}else{0};let 丏=C::from((G::一(一).且()&l.丣).count());let 乇=if 丏<=1{p.伡}else{0};let
乒=if l.丫.test(一){p.乒}else{0};let 乒=if 一==佭(l.丂)&&l.丫.test(一){乒+p.佭}else{乒};let 侀=if 乐==0{p.伔}else{0};let 仪=p.仪*(22-C::from(l.伢[一].min(22)));let 今=p.今*C::from((G::一(一).且()&l.丅).count());p.乐*乐+p.佣*佣-伒+p.伏*丏-乇+乒-侀+仪-今}fn
丒(&self,丕:G)->M<F>{let 农=self.乣.亃(self.丂);丕.iter().max_by_key(|&一|(self.下(一),伦(俙(农,一))))}fn 侥(&mut self,一:F){let l=self;l.乃.clear(一);l.举.clear(一);l.丣.丨(一);l.丅.丨(一);}}fn
佂(j:&mut I,丘:L,万:&mut Vec<L>)->O{let 倈=j.乔(丘);if 倈{万.push(丘);}倈}fn 东(j:&mut I,专:F,也:F,万:&mut Vec<L>)->O{let Some((並,_))=j.仫(专)else{return false;};let(x,y)=低(也);佂(j,L::亨{並,x,y},万)}fn
冯(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-倄}#[derive(Clone,Copy)]enum 乽{伩,他{丩:K,丅:K},}fn 俚(j:&I,乣:&临,仜:乽)->J<L>{let mut 九=j.clone();let
mut 与=仚::丽(j,乣);let mut 万=J::new();亱(&mut 九,&mut 与,&mut 万);match 仜{乽::伩=>典(&mut 九,&mut 与,&mut 万),乽::他{丩,丅}=>{儴(&mut 九,&mut 与,丩,丅,&mut 万)}}万}fn 亱(j:&mut
I,与:&mut 仚<'_>,万:&mut Vec<L>){let 丂=与.丂;let mut 亐:J<F> =J::new();loop{let 乆=j.了(丂,1);let mut 价:M<(Z,F)> =None;for 专 in 冡(与.乣.亃(丂),j.交()){if 亐.contains(&专){continue;}let
仏=(G::一(专).且()&与.乃&乆).count();if 仏==0{亐.push(专);}else if 价.is_none_or(|(n,_)|仏<n){价=Some((仏,专));}}let Some((_,专))=价 else{break;};与.丅.clear(专);match 与.丒(G::一(专).且()&与.乃&乆){Some(也)if
东(j,专,也,万)=>与.侥(也),_=>{与.丅.丨(专);亐.push(专);}}}for 专 in 亐{if!j.交().test(专){continue;}let 世=[与.举,与.乃].into_iter().find_map(|丕|{丕.iter().min_by_key(|&一|{(j.map().乗(专,一),俙(与.乣.亃(丂),一),)})});if
let Some(世)=世{东(j,专,世,万);}}}fn 典(j:&mut I,与:&mut 仚<'_>,万:&mut Vec<L>){let 丂=与.丂;let p=与.乣;let h=(p.佬-C::from(j.乀())).max(p.偉);let 冢=(C::from(儺(j))-p.借).max(0)/p.倞.max(1)+p.作;loop{let
三=j.三(丂);let 丅=j.俛(丂)as C;let 仺=C::from(与.举.count());let 一=与.丒(j.似(丂)&与.乃&j.了(丂,1));let 偻=冯(h,(仺/(丅+1)).min(冢));let 倘=一.is_some()&&三>=倄&&偻>0;let 偊=4*h-亶;let
乒=偋(j,与);let 儚=乒.is_some()&&三>=亶&&偊>0;if 儚&&(!倘||偊>=偻){let(x,y)=低(乒.unwrap_or_default());if 佂(j,L::亷{x,y},万){continue;}break;}let Some(一)=一.filter(|_|倘)else{break;};let(x,y)=低(一);if!佂(j,L::井{七:1,x,y},万){break;}与.侥(一);}}fn
偋(j:&I,与:&仚<'_>)->M<F>{let 丂=与.丂;(j.map().丫&j.丁(丂)&j.仞()).iter().filter(|&乒|与.丑[乒]>与.乣.佽).min_by_key(|&乒|{(j.map().乗(U[丂],乒),俙(与.乣.亃(丂),乒),)})}fn 儴(j:&mut
I,与:&mut 仚<'_>,丩:K,丅:K,万:&mut Vec<L>,){let 丂=与.丂;for _ in 0..丩{let Some(乒)=偋(j,与)else{break;};let(x,y)=低(乒);if!佂(j,L::亷{x,y},万){break;}}for _ in 0..丅{let
Some(一)=与.丒(j.似(丂)&与.乃&j.了(丂,1))else{break;};let(x,y)=低(一);if!佂(j,L::井{七:1,x,y},万){break;}与.侥(一);}}fn 亥(j:&I)->O{if j.丝().is_some(){return false;}let 丂=j.丟();let
三=j.三(丂);let 为=伀::丽(j,丂,true);j.丙(1-丂).iter().any(|一|为.丌[一]<=三)}#[derive(Clone,Copy)]struct 乌{乲:K,仜:乽,}const 俟:K=K::MAX;const 傋:[乽;8]=[乽::伩,乽::他{丩:0,丅:0},乽::他{丩:0,丅:1},乽::他{丩:0,丅:2},乽::他{丩:0,丅:俟,},乽::他{丩:1,丅:0},乽::他{丩:1,丅:1},乽::他{丩:1,丅:俟,},];struct
俦<'a>{丼:&'a[临],伻:临,之:乌,介:M<习>,冈:伫,}impl 俦<'_>{fn 乣(&self,东:乌)->&临{&self.丼[F::from(东.乲)%self.丼.len()]}fn 丆(&self,j:&I,东:乌)->J<L>{俚(j,self.乣(东),东.仜)}}fn
俋(j:&I,丂:F)->Q{let mut hash:Q=0xcbf29ce484222325;let mut 侼=|产:Q|hash=(hash^产).wrapping_mul(0x0100000001b3);for(冝,乵)in[j.丙(丂),j.丅(丂),j.丩()].into_iter().enumerate(){for
一 in 乵.iter(){侼(((冝 as Q)<<8)|一 as Q);}侼(0xff);}侼(j.三(丂)as Q);hash}enum 仙{伂{乱:F,亊:F,乄:付,佼:Z,},}enum 仱{俹,信,}struct 亅{亳:仙,丼:J<临>,伻:临,上:J<乌>,佪:J<Q>,伝:F,两:Z,佋:仱,伜:O,}impl
亅{fn 丽(亳:仙,丼:J<临>,伻:临)->亅{亅{亳,丼,伻,上:J::new(),佪:J::new(),伝:0,两:0,佋:仱::俹,伜:false,}}fn 冾(mut self,佋:仱)->亅{self.佋=佋;self}fn 其(&mut self,j:&I)->O{let l=self;let
冏=matches!(l.亳,仙::伂{..});let 具=!冏&&l.两>0&&l.伝>=l.佪.len();if!l.伜&&(具||亥(j)){l.伜=true;}!l.伜}fn 両(&mut self){self.伜=true;}fn 与(&mut self,j:&I,介:M<习>)->J<L>{let
l=self;if l.两==0&&matches!(l.亳,仙::伂{..}){let 丂=j.丟();let 儉=match l.佋{仱::俹=>false,仱::信=>丂==1,};if 儉{let 亃=兟(j,丂);for 乣 in l.丼.iter_mut(){if 丂==1{乣.侁=亃;}else{乣.併=亃;}}}}let
倦=俦{丼:&l.丼,伻:l.伻,之:乌{乲:0,仜:乽::伩,},介,冈:伫::傕,};let 丂=j.丟();let 公=l.佪.get(l.伝)==Some(&俋(j,丂));let 儳=matches!(l.亳,仙::伂{佼,..}if 佼>0&&j.乀()>=佼);if!公||儳{let first=l.两==0;l.上=match
l.亳{仙::伂{乱,亊,乄,..}=>{let 乄=&乄;let 之=僣;let mut 丞=上(j,&l.丼,之,乱,亊,介,乄,);丞.resize(乱,之);丞}};l.佪=match l.亳{仙::伂{..}=>冐(j,&l.丼,&l.上),};l.伝=0;l.两+=1;}let 东=l.上.get(l.伝).copied().unwrap_or(倦.之);l.伝+=1;倦.丆(j,东)}}fn
冐(j:&I,丼:&[临],上:&[乌])->J<Q>{let 丂=j.丟();let mut 偁=J::with_capacity(上.len());let mut 亵=j.clone();for&东 in 上{if 亵.丝().is_some(){break;}偁.push(俋(&亵,丂));亵=侚(&亵,&丆(&亵,丼,东));}偁}const
僾:C=3;struct 伫{乱:C,}impl 伫{const 傕:伫=伫{乱:僾};}fn 丞(j:&I,专:G)->[K;T]{let 丗=j.map().丗;let mut 乜=[K::MAX;T];let mut 乢=专&丗;let mut 丰=乢;let mut d=0u8;while!乢.is_empty(){for
一 in 乢.iter(){乜[一]=d;}let 丄=(乢.且()&丗).不(丰);丰|=丄;乢=丄;d=d.saturating_add(1);}乜}fn 决(j:&I,q:F)->C{let 丣=丞(j,j.丁(q));let 丑=丞(j,j.丁(1-q));j.map().丗.iter().map(|一|match
丣[一].cmp(&丑[一]){_ if 丣[一]==K::MAX=>0,俞=>2,俜=>1,保=>0,}).sum()}const 僨:[临;27]=丼();const 僣:乌=乌{乲:16,仜:乽::伩,};const fn 丼()->[临;27]{let 伏=[0,2,4];let 伡=[0,3,6];let
仪=[0,1,2];let mut 万=[临::佚;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 伔=if g>0||t>0{4}else{0};万[i]=临::佚.冽(伏[g],伡[t],0).冼(伔,仪[w]);i+=1;}万}#[derive(Default)]struct
侗{丕:C,丢:C,三:C,乷:C,丮:C,佌:C,为:C,仼:C,}#[derive(Clone,Copy)]struct 付{丕:C,丢:C,三:C,丮:C,乷:C,佌:C,为:C,仼:C,乫:C,侠:O,乎:五,}#[derive(Clone,Copy,PartialEq)]enum 五{俳,俥(侎),侏{仇:C},仰(仰),俠,}fn
冣(j:&I,q:F)->[K;T]{let 丣=乶(j,G::一(U[q]));let 丑=乶(j,G::一(U[1-q]));let mut 京=G::P;let mut 举=G::P;for c in j.map().丗.iter(){if 丣[c]==K::MAX||丑[c]==K::MAX{continue;}if
丣[c]==丑[c]{京.丨(c);}if 丣[c]<=丑[c]{举.丨(c);}}let d=乶(j,京);let mut 万=[K::MAX;T];for c in 举.iter(){万[c]=d[c];}万}fn 儑(j:&I,q:F,京:&[K;T])->C{let d=乶(j,j.丁(q));(0..T).filter(|&c|京[c]!=K::MAX&&d[c]!=K::MAX).map(|c|match
d[c].cmp(&京[c]){俞=>2,俜=>1,保=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仰{僙,}impl 仰{fn 仮(self,a:C,b:C,d:C)->C{let 仸=(a-b).abs()/2;match self{仰::僙=>a.min(d/2),}}}fn
儷(j:&I,q:F,侪:仰)->[C;T]{let 丣=乶(j,G::一(U[q]));let 丑=乶(j,G::一(U[1-q]));let d=C::from(丣[U[1-q]]);let mut 万=[0;T];for c in 0..T{if 丣[c]!=K::MAX&&丑[c]!=K::MAX{万[c]=侪.仮(C::from(丣[c]),C::from(丑[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侎{僸(C),}impl 侎{fn 仮(self,仸:C)->C{match self{侎::僸(买)=>(买-仸).max(0).pow(2),}}}type 佖=[C;4];fn 冉(j:&I,q:F)->[C;T]{struct 俨{丁:G,伴:[住;T],仠:[住;T],仐:[C;T],丮:[C;T],侅:住,}fn
侈(d:&mut 俨,v:F){d.侅+=1;d.伴[v]=d.侅;d.仠[v]=d.侅;d.仐[v]=1;for w in(G::一(v).且()&d.丁).iter(){if d.伴[w]==0{侈(d,w);d.仐[v]+=d.仐[w];d.仠[v]=d.仠[v].min(d.仠[w]);if
d.仠[w]>=d.伴[v]{d.丮[v]+=d.仐[w];}}else{d.仠[v]=d.仠[v].min(d.伴[w]);}}}let mut d=俨{丁:j.丁(q),伴:[0;T],仠:[0;T],仐:[0;T],丮:[0;T],侅:0,};let 中=U[q];if d.丁.test(中){侈(&mut
d,中);}d.丮[中]=0;d.丮}fn 冋(j:&I,q:F)->侗{let 丁=j.丁(q);let 丮=冉(j,q);let 伢=乶(j,G::一(U[1-q]));let mut 万=侗{丕:C::from(丁.count()),丢:j.丢(q),三:j.三(q),为:C::MAX,仼:决(j,q)/2,..侗::default()};for
一 in 丁.iter(){if 丮[一]>0{万.乷+=1;万.丮=万.丮.max(丮[一]);}if 一!=U[q]&&(G::一(一).且()&丁).count()<=1{万.佌+=1;}万.为=万.为.min(C::from(伢[一]));}万}fn 冱(j:&I,q:F,乄:&付,伺:G)->C{let
伸=C::from((j.丙(q)&伺).count());let s=冋(j,q);let o=乄;o.丕*s.丕+o.丢*s.丢+o.三*s.三-o.丮*s.丮-o.乷*s.乷-o.佌*s.佌-o.为*s.为.min(30)+o.仼*s.仼+o.乫*伸}fn 佴(j:&I)->G{伬::令(j).佴()}fn
兜(j:&I)->G{let 丣=乶(j,G::一(U[0]));let 丑=乶(j,G::一(U[1]));let mut 乿=G::P;for c in j.map().丗.iter(){if 丣[c]!=K::MAX&&丑[c]!=K::MAX&&丣[c].abs_diff(丑[c])<=2{乿.丨(c);}}乿}fn
仹(j:&I)->[C;T]{let a=乶(j,G::一(U[0]));let b=乶(j,G::一(U[1]));let mut 万=[C::MAX;T];for c in 0..T{if a[c]!=K::MAX&&b[c]!=K::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伅{乫:G,乿:G,乲:[C;T],仹:[C;T],乢:G,京:[K;T],}impl 伅{fn 令(j:&I,乄:&付)->伅{let 偅=matches!(乄.乎,五::俳);let mut 乲=[0;T];if let 五::俥(儦)=乄.乎{for(w,仸)in 乲.iter_mut().zip(仹(j)){*w=if
仸==C::MAX{0}else{儦.仮(仸)};}}if let 五::仰(侪)=乄.乎{乲=儷(j,j.丟(),侪);}let(兾,乢)=match 乄.乎{五::侏{..}=>{let r=仹(j);let mut f=G::P;for(c,&仸)in r.iter().enumerate(){if
仸==0{f.丨(c);}}(r,f)}_=>([C::MAX;T],G::P),};伅{乲,仹:兾,乢,京:if 乄.乎==五::俠{冣(j,j.丟())}else{[K::MAX;T]},乫:if 乄.乫!=0||偅{伬::令(j).佴()}else{G::P},乿:if 偅{兜(j)}else{G::P},}}}fn
伕(j:&I,q:F,乄:&付,乨:伅)->佖{let 传=冱(j,q,乄,乨.乫);match 乄.乎{五::俥(_)|五::仰(_)=>{let 丁=j.丁(q);let 冺:C=丁.iter().map(|c|乨.乲[c]).sum();[C::from(丁.count()),冺,传,0]}五::侏{仇}=>{let
丁=j.丁(q);let d=乶(j,丁);let 儶:C=乨.乢.iter().map(|c|C::from(d[c]).min(仇)).sum();[C::from(丁.count()),-儶,传,0]}五::俠=>[C::from(j.丁(q).count()),儑(j,q,&乨.京),传,0,],五::俳=>{let
丙=j.丙(q);let 乫=C::from((丙&乨.乫).count());let 乿=C::from((丙&乨.乿).count());match 乄.乎{_=>[C::from(j.丁(q).count()),乫,乿,传],}}}}fn 侚(j:&I,丆:&[L])->I{let mut 丄=j.clone();丄.俁(丆);if
丄.丝().is_none(){丄.俁(&[]);}丄}fn 丆(j:&I,丼:&[临],东:乌)->J<L>{俚(j,&丼[F::from(东.乲)%丼.len()],东.仜,)}fn 偘(j:&I,丼:&[临],上:&[乌],之:乌,乱:F,)->I{let mut 亵=j.clone();for
与 in 0..乱{if 亵.丝().is_some(){break;}let 东=上.get(与).copied().unwrap_or(之);亵=侚(&亵,&丆(&亵,丼,东));}亵}fn 冗(j:&I,丼:&[临],侠:O)->J<(乌,J<L>)>{let mut 万:J<(乌,J<L>)>
=J::new();for 乲 in 0..丼.len().min(F::from(K::MAX)){for&仜 in&傋{let 东=乌{乲:乲 as K,仜,};let c=丆(j,丼,东);if!万.iter().any(|(_,丛)|*丛==c){万.push((东,c));}}}万}fn 儏(j:&I,丼:&[临],之:乌,乱:F,亊:F,介:M<习>,乄:&付,)->J<乌>{let
丂=j.丟();let 佀=||介.is_some_and(|t|习::now()>=t);let 乨=伅::令(j,乄);let 什=|上:&[乌]|伕(&偘(j,丼,上,之,乱),丂,乄,乨);let mut 丒:(佖,J<乌>)=(什(&[]),J::new());let mut 乢:J<(I,J<乌>)>
=vec![(j.clone(),J::new())];for 儩 in 0..乱{let mut 仈:J<(佖,I,J<乌>)> =J::new();let mut 丰:HashMap<Q,F> =HashMap::new();for(偎,上)in&乢{if 佀(){break;}for(东,c)in
冗(偎,丼,乄.侠){let 丄=侚(偎,&c);let mut 侤=上.clone();侤.push(东);let v=伕(&丄,丂,乄,乨);let 伕=俋(&丄,丂);match 丰.get(&伕){Some(&串)if 仈[串].0>=v=>{}Some(&串)=>仈[串]=(v,丄,侤),None=>{丰.insert(伕,仈.len());仈.push((v,丄,侤));}}}}if
仈.is_empty(){break;}仈.sort_by(|a,b|b.0 .cmp(&a.0));仈.truncate(亊);let 仍=儩+1==乱||佀();for(i,(_,_,上))in 仈.iter().take(if 仍{亊}else{1}).enumerate(){if i>0&&佀(){break;}let
v=什(上);if v>丒.0{丒=(v,上.clone());}}if 仍{break;}乢=仈.into_iter().map(|(_,s,p)|(s,p)).collect();}丒.1}fn 上(j:&I,丼:&[临],之:乌,乱:F,党:F,介:M<习>,乄:&付,)->J<乌>{let 丂=j.丟();let
乨=伅::令(j,乄);let 什=|上:&[乌]|伕(&偘(j,丼,上,之,乱),丂,乄,乨);let mut 丒:(佖,J<乌>)=(什(&[]),J::new());let mut 亊=2;loop{let 丳=儏(j,丼,之,乱,亊,介,乄);let v=什(&丳);if v>丒.0{丒=(v,丳);}let
佀=介.is_some_and(|t|习::now()>=t);if 佀||(介.is_none()&&亊>=党){break;}亊*=2;}丒.1}const 僰:Z=7;fn 偓(q:F,亃:O)->临{临{佽:K::MAX,今:2,佬:18,作:0,侁:亃&&q==1,併:亃&&q==0,..临::佚}}fn
偡(j:&I,丂:F,亃:O)->C{let mut j=j.clone();let 乁=偓(丂,亃);let 丑=偓(1-丂,false);loop{if j.丝().is_some()||j.乀()>=僰||亥(&j){break;}let 乣=if j.丟()==丂{&乁}else{&丑};let
丆=俚(&j,乣,乽::伩);j.俁(&丆);}let 丣=乶(&j,j.丁(丂));let 丛=乶(&j,j.丁(1-丂));let mut 件=0;for c in j.map().丗.iter(){match 丣[c].cmp(&丛[c]){俞=>件+=1,保=>件-=1,俜=>{}}}件}fn
兟(j:&I,丂:F)->O{偡(j,丂,true)>=偡(j,丂,false)}const 傪:F=4+12;fn 乱(侴:impl BufRead,mut 佹:impl Write,mut 侞:impl FnMut(&str,&str,Z,习)->乩,)->Result<(),乩>{let mut
乍=俴{停:侴};let Some(first)=乍.乇()?else{return Ok(());};let mut 伓=format!("{first}\n");乍.take(丶(&first,"mine spot count")?,&mut 伓)?;let mut 与=0;loop{let Some(first)=乍.乇()?else{return
Ok(());};let 乓=习::now();与+=1;let mut 亦=format!("{first}\n");乍.take(傪-1,&mut 亦)?;for 乳 in["building count","unit count"]{let 乇=乍.偟()?;let n=丶(&乇,乳)?;亦.push_str(&乇);亦.push('\n');乍.take(n,&mut
亦)?;}let 侞=侞(&伓,&亦,与,乓);writeln!(佹,"{}",侞).and_then(|()|佹.flush()).map_err(|仴|format!("turn {}: cannot write the answer: {}",与,仴))?;}}struct 俴<R>{停:R,}impl<R:BufRead>俴<R>{fn
乇(&mut self)->Result<M<乩>,乩>{let mut 乇=乩::new();match self.停.read_line(&mut 乇){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(乇.trim_end_matches(['\r','\n']).to_string())),Err(仴)=>Err(format!("cannot read input: {}",仴)),}}fn
偟(&mut self)->Result<乩,乩>{self.乇()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亦:&mut String)->Result<(),乩>{for
_ in 0..n{亦.push_str(&self.偟()?);亦.push('\n');}Ok(())}}fn 丶(乇:&str,乳:&str)->Result<F,乩>{match 乇.trim().parse::<F>(){Ok(n)if n<=僁=>Ok(n),_=>Err(format!("bad {} {:?}",乳,乇)),}}const
僁:F=144;const 僺:C=3;const 傲:C=2;const 僅:F=16;fn 兴(j:&I,万:&mut Vec<L>){let q=j.丟();let mut 亳=俼{s:j.clone(),q,丷:1-q,世:U[1-q],佫:U[q],与:j.乀(),万,};亳.但();}struct
俼<'a>{s:I,q:F,丷:F,世:F,佫:F,与:Z,万:&'a mut Vec<L>,}fn 侉(一:F)->(K,K){((一%Y)as K,(一/Y)as K)}fn 侽(並:Z,一:F)->L{let(x,y)=侉(一);L::亨{並,x,y}}fn 偸(七:K,一:F)->L{let(x,y)=侉(一);L::井{七,x,y}}impl
俼<'_>{fn 但(&mut self){let l=self;if l.仟(){return;}l.亱();if l.仟(){return;}l.亖();l.冩();}fn 乜(&self,专:F,也:F)->C{C::from(self.s.map().乗(专,也))}fn 乔(&mut self,丘:L)->O{let
乬=self.s.乔(丘);if 乬{self.万.push(丘);}乬}fn 伣(&self,丿:&I)->O{丿.丝()==Some(乡::于(self.q))}fn 仟(&mut self)->O{let l=self;if l.s.丝().is_some(){return false;}for
一 in l.s.交().iter(){if l.乜(一,l.世)!=1{continue;}let Some((並,_))=l.s.仫(一)else{continue;};let 丘=侽(並,l.世);let mut 丿=l.s.clone();if 丿.乔(丘)&&l.伣(&丿){return l.乔(丘);}}let
Some(乕)=l.儜()else{return false;};let mut 丿=l.s.clone();if!乕.iter().all(|&丘|丿.乔(丘))||!l.伣(&丿){return false;}for 丘 in 乕{l.乔(丘);}true}fn 儜(&self)->M<J<L>>{if
self.兰(){debug_assert!(self.健().is_none());return None;}self.健()}fn 兰(&self)->O{let l=self;let 三=l.s.三(l.q);let mut 丯=l.s.丁(l.q);let mut 丞=0;while!丯.test(l.世){丞+=1;let
倹=丯|丯.且();if 10*丞>三||倹==丯{return true;}丯=倹;}false}fn 健(&self)->M<J<L>>{let l=self;const 俫:C=C::MAX;let 亂=l.s.丸().亯();let 乆:J<G> =(1..=亂).map(|七|l.s.了(l.q,七)).collect();let
仳=|一:F|{乆.iter().position(|乵|乵.test(一)).map(|丈|(丈 as K+1,10*(丈 as C+1)))};let 丁=l.s.丁(l.q);let mut 丌=[俫;T];let mut 久=[F::MAX;T];let mut 乬=[false;T];for
一 in 丁.iter(){丌[一]=0;}loop{let mut 丄:M<F> =None;for 一 in 0..T{if!乬[一]&&丌[一]<俫&&丄.is_none_or(|n|丌[一]<丌[n]){丄=Some(一);}}let Some(一)=丄 else{break;};if 丌[一]>l.s.三(l.q){break;}乬[一]=true;if
一==l.世{break;}for&丵 in&l.s.map().且[0][一]{if 丵==亝{break;}let 丵=F::from(丵);if 乬[丵]||丁.test(丵){continue;}let Some((_,亘))=仳(丵)else{continue;};if 丌[一]+亘<丌[丵]{丌[丵]=丌[一]+亘;久[丵]=一;}}}if
丌[l.世]>l.s.三(l.q){return None;}let mut 乕=J::new();let mut 一=l.世;while!丁.test(一){let(七,_)=仳(一)?;乕.push(偸(七,一));一=久[一];}乕.reverse();Some(乕)}fn 亡(&self,丱:&I)->C{let(丂,仩)=(self.q,self.丷);let
久=&self.s;let 丶=|乵:G|C::from(乵.count());let 丏=丶(丱.丙(丂))-丶(久.丙(丂));let 侂=丶(久.丙(仩))-丶(丱.丙(仩));let 众=丶(久.丁(仩))-丶(丱.丁(仩));let 佰=久.伙(仩)-丱.伙(仩);let 丩=丶(久.丩()&久.丙(仩))-丶(丱.丩()&丱.丙(仩));12*丏+20*侂+8*(众-侂).max(0)+5*佰+25*丩}fn
偪(&self,一:F)->C{let l=self;let 乒=l.s.map().丫.test(一);if 乒&&l.s.丸().佝()&&!l.s.丙(l.q).test(一){20}else{0}}fn 倮(&self,丐:C)->O{let l=self;l.s.丅(l.丷).iter().any(|一|l.乜(一,l.佫)<=丐)}fn
亱(&mut self){let l=self;let mut 丅:J<(C,F)> =l.s.交().iter().map(|一|(l.乜(一,l.世),一)).collect();丅.sort_unstable();for(亽,一)in 丅{if l.s.丝().is_some(){return;}let
Some((並,七))=l.s.仫(一)else{continue;};let 乆=l.s.了(l.q,七);let 丵=l.s.map().且[l.q][一];let mut 丒:M<(C,F)> =None;for&丄 in 丵.iter().take_while(|&&丄|丄!=亝){let 丄=F::from(丄);if!乆.test(丄){continue;}let
mut 丿=l.s.clone();if!丿.乔(侽(並,丄)){continue;}let 下=if l.伣(&丿){100000}else{l.亡(&丿)+10*(亽-l.乜(丄,l.世))+l.偪(丄)};if 丒.is_none_or(|(买,_)|下>买){丒=Some((下,丄));}}if
let Some((下,丄))=丒{if 下>0{l.乔(侽(並,丄));}}}}fn 亖(&mut self){let l=self;if l.s.丝().is_some(){return;}if l.倮(僺){l.冥();}else{l.丩();}}fn 冥(&mut self){let l=self;if!l.s.丸().伭()||l.s.三(l.q)<亶{return;}let
丵=l.s.map().且[l.q][l.佫];let 丕:J<F> =丵.iter().take_while(|&&一|一!=亝).map(|&一|F::from(一)).collect();let 乁=l.s.丙(l.q);if 丕.iter().any(|&一|乁.test(一)&&l.s.乧().test(一)){return;}for
一 in 丕{let(x,y)=侉(一);if l.乔(L::些{x,y}){return;}}}fn 丩(&mut self){let l=self;if!l.s.丸().佝(){return;}while l.s.三(l.q)>=亶{let 乃=l.s.map().丫&l.s.丙(l.q)&l.s.丁(l.q)&l.s.仞();let
Some(一)=乃.iter().min_by_key(|&一|(l.乜(一,l.佫),一))else{return;};let(x,y)=侉(一);if!l.乔(L::亷{x,y}){return;}}}fn 冩(&mut self){let l=self;let 偠=if l.与<=3{0}else{5};for
_ in 0..僅{if l.s.丝().is_some(){return;}let 三=l.s.三(l.q);if 三<10{return;}let 光=l.倮(傲);let 丯=l.s.似(l.q);let mut 丒:M<(C,L)> =None;let mut 俎:M<(C,L)> =None;let
mut 倐=G::P;for 七 in 1..=l.s.丸().亯(){let 乆=l.s.了(l.q,七);let 仏=(丯&乆).不(倐);倐=乆;let 亘=10*C::from(七);if 亘>三{continue;}for 一 in 仏.iter(){let 丘=偸(七,一);let mut
丿=l.s.clone();if!丿.乔(丘){continue;}let 丧=丿.三(l.q);let 丢=丿.丢(l.q);let 佰=l.s.伙(l.丷)-丿.伙(l.丷);let 儇=if 佰>0&&光{丧+丢>=0}else{丢>=0&&(丧>=偠||佰>0)};if!儇{continue;}let
亡=l.亡(&丿);let 下=亡+l.偪(一)-6*l.乜(一,l.世)-10*(C::from(七)-1);if 亡>0{if 丒.is_none_or(|(买,_)|下>买){丒=Some((下,丘));}}else if 丢>=3&&丧>=偠+10&&七==1{if 俎.is_none_or(|(买,_)|下>买){俎=Some((下,丘));}}}}let
Some((_,丘))=丒.or(俎)else{return;};if!l.乔(丘){return;}}}}fn 兀(j:&I,万:&mut Vec<L>){万.clear();兴(j,万);}const 乴:C=C::MAX;const 僄:F=8;struct 伀{丌:[C;T],久:[K;T],}fn
佥(j:&I,q:F,亱:O,世:F)->C{倡(j,q,亓(j,q,亱),世)}fn 倡(j:&I,q:F,亓:G,世:F)->C{let mut 丌=乴;伍(j,q,亓,|东,丽|{if 丽.test(世){丌=10*东 as C;}丌!=乴});丌}fn 倢(j:&I,q:F,亓:G,世:F,丐:C,)->C{let
mut 丌=乴;伍(j,q,亓,|东,丽|{if 10*东 as C>丐{return true;}if 丽.test(世){丌=10*东 as C;}丌!=乴});丌}fn 兹(j:&I,q:F,亓:G,丬:C,世:F,丐:C,)->(G,C){let mut 亥=G::P;let mut 丌=乴;伍(j,q,亓,|东,丽|{let
串=10*东 as C;if 串>丬&&(串>丐||丌!=乴){return true;}if 串<=丬{亥|=丽;}if 串<=丐&&丌==乴&&丽.test(世){丌=串;}丌!=乴&&串+10>丬});(亥.不(j.丁(q)),丌)}fn 倣(j:&I,q:F,亱:O,世:F,丐:C,)->C{倢(j,q,亓(j,q,亱),世,丐)}fn
俄(j:&I,q:F,亓:G,丬:C)->G{let mut 亥=G::P;伍(j,q,亓,|东,丽|{if 10*东 as C>丬{return true;}亥|=丽;false});亥.不(j.丁(q))}fn 儞(j:&I,q:F,亓:G)->[C;T]{let mut 仲=[乴;T];伍(j,q,亓,|东,丽|{for
一 in 丽.iter(){仲[一]=10*东 as C;}false});仲}fn 儸(j:&I,q:F,亗:F,丐:C)->M<F>{const 俲:F=40;if 丐/10>=俲 as C{let 为=伀::丽(j,q,false);if 为.丌[亗]==乴||为.丌[亗]>丐{return None;}return
为.path(亗).first().copied();}let mut 偄=[G::P;俲];let mut 丳=None;伍(j,q,G::P,|东,丽|{if 10*东 as C>丐{return true;}偄[东]=丽;if 丽.test(亗){丳=Some(东);}丳.is_some()});let
mut 丞=丳?;let mut 一=亗;while 丞>0{let 亘=F::from(偆(j,q,一)?);let 久=丞.checked_sub(亘)?;if 久==0{return Some(一);}一=(G::丵(一)&偄[久]).iter().next()?;丞=久;}None}fn 亓(j:&I,q:F,亱:O)->G{if
亱&&q==j.丟(){j.交()}else{G::P}}fn 伍(j:&I,q:F,亓:G,mut 侈:impl FnMut(F,G)->O,){let 亂=j.丸().亯();let mut 仳=[G::P;3];let mut 了=[G::P;3];let mut 丰=G::P;let 估=j.佨(q);for
七 in 1..=亂{let 乵=估[F::from(七)-1];了[F::from(七)-1]=乵;仳[F::from(七)-1]=乵.不(丰);丰|=乵;}let mut 乐=[j.丁(q),G::P,G::P,G::P];let 兢=亓&j.丅(q);for 七 in 1..=亂{let 冟=兢&j.仒(七);乐[0]|=冟.且()&了[F::from(七)-1];}let[mut
乮,mut 佸,mut 侇,mut 俗]=乐;let mut 乬=G::P;for 东 in 0..{let 丽=乮.不(乬);if 侈(东,丽){return;}乬|=丽;let 丄=丽.且().不(乬);佸|=丄&仳[0];侇|=丄&仳[1];俗|=丄&仳[2];(乮,佸,侇,俗)=(佸,侇,俗,G::P);if
丽.is_empty()&&乮.不(乬).is_empty()&&佸.不(乬).is_empty()&&侇.不(乬).is_empty(){break;}}}impl 伀{fn 丽(j:&I,q:F,亱:O)->伀{let 亂=F::from(j.丸().亯());let mut 乆=[G::P;3];let
估=j.佨(q);乆[..亂].copy_from_slice(&估[..亂]);let 丁=j.丁(q);let 且=&j.map().且[0];let mut 丌=[乴;T];let mut 久=[亝;T];let mut 乐=[G::P;4];for 一 in 丁.iter(){丌[一]=0;}乐[0]=丁;if
亱&&q==j.丟(){for 专 in j.交().iter(){let Some(七)=j.冮(专)else{continue;};let 丞=G::一(专).且()&乆[F::from(七)-1];for 一 in 丞.iter(){丌[一]=0;}乐[0]|=丞;}}let mut 偧=G::P;let
mut 丧=乐[0].count();let mut 东=0;while 丧>0{let 亽=乐[东%4];乐[东%4]=G::P;for 一 in 亽.iter(){丧-=1;偧.丨(一);for&丄 in&且[一]{if 丄==亝{break;}let 丄=F::from(丄);if 偧.test(丄)||丁.test(丄){continue;}let
Some(七)=乆[..亂].iter().position(|乵|乵.test(丄))else{continue;};let 俘=丌[一]+10*(七 as C+1);if 俘<丌[丄]{if 丌[丄]==乴{丧+=1;}else{乐[(丌[丄]/10)as F%4].clear(丄);}乐[(俘/10)as
F%4].丨(丄);丌[丄]=俘;久[丄]=一 as K;}}}东+=1;}伀{丌,久}}fn path(&self,世:F)->J<F>{let mut path=J::new();if 世>=T||self.丌[世]==乴{return path;}let mut 一=世;while self.久[一]!=亝{path.push(一);一=F::from(self.久[一]);}path.reverse();path}}struct
佒{丆:J<L>,丌:C,}fn 偆(j:&I,q:F,一:F)->M<K>{(1..=j.丸().亯()).find(|&七|j.佡(q,七,一))}fn 兽(九:&mut I,丂:F,亗:F,丬:C,丆:&mut Vec<L>,争:&mut i64,)->O{loop{if 九.丝()==Some(乡::于(丂)){return
true;}if 九.丙(丂).test(亗)&&九.丁(丂).test(亗){return true;}let Some(一)=儸(九,丂,亗,丬-*争)else{return false;};let Some(七)=偆(九,丂,一)else{return false;};let 丘=L::井{七,x:(一%Y)as
K,y:(一/Y)as K,};if!九.乔(丘){return false;}*争+=10*C::from(七);丆.push(丘);}}fn 倍(j:&I,丂:F,儿:&[F],丬:C)->M<佒>{let mut 九=j.clone();let mut 丆=J::new();let mut 争=0;for&亗
in 儿{if!兽(&mut 九,丂,亗,丬,&mut 丆,&mut 争){return None;}}(争<=丬).then_some(佒{丆,丌:争,})}fn 冪(j:&I,丂:F,世:F)->C{let 丗=j.map().丗;let 丙=j.丙(丂)&丗;let 佢=|mut 么:G|loop{let
丄=么|(么.且()&丙);if 丄==么{return 么;}么=丄;};let mut 么=佢(j.丁(丂));let mut 丞=0;while!么.test(世){let 丽=么.且().不(么)&丗;if 丽.is_empty(){return C::MAX/20;}么=佢(么|丽);丞+=1;}丞}fn
侣(j:&I,世:F,丬:C)->M<佒>{if 丬<0||j.丝().is_some()||世>=T||j.map().乺.test(世){return None;}let 丂=j.丟();if j.丙(丂).test(世)&&j.丁(丂).test(世){return Some(佒{丆:J::new(),丌:0,});}if
10*冪(j,丂,世)>丬{return None;}let mut 丒=倍(j,丂,&[世],丬);let first=伀::丽(j,丂,false);let mut 乧:J<F> =(j.乧()&j.丙(1-丂)).iter().filter(|&书|书!=世&&first.丌[书]!=乴).collect();乧.sort_by_key(|&书|(j.map().乗(书,世),书));乧.truncate(僄);for
书 in 乧{if let Some(乕)=倍(j,丂,&[书,世],丬){if 丒.as_ref().is_none_or(|买|乕.丌<买.丌){丒=Some(乕);}}}丒}const 僃:F=20000;#[derive(Clone)]struct 份{丆:J<L>,丌:C,丕:C,丅:C,亖:C,丢:C,业:C,}#[derive(Default)]struct
侐(Q);impl std::hash::Hasher for 侐{fn finish(&self)->Q{self.0^(self.0>>29)}fn write(&mut self,儘:&[K]){let mut 仁=儘.chunks_exact(8);for 产 in&mut 仁{let mut
倬=[0u8;8];倬.copy_from_slice(产);self.write_u64(Q::from_le_bytes(倬));}for&儗 in 仁.remainder(){self.write_u64(Q::from(儗));}}fn write_u64(&mut self,产:Q){self.0=(self.0
.rotate_left(5)^产).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,产:F){self.write_u64(产 as Q);}}struct 侒{丕:C,丅:C,亖:C,}fn 倽(j:&I,q:F)->侒{let
丁=j.丁(q);let 丅=j.丅(q)&丁;let 下=偺(j,丅);侒{丕:C::from(丁.count()),丅:下,亖:C::from(((j.丩()|j.乧())&丁).count()),}}struct 倁{丂:F,伤:G,久:侒,丢:C,亮:F,丬:C,伛:F,path:J<L>,丳:J<份>,index:HashMap<伨,F,BuildHasherDefault<侐>>,}type
伨=[Q;3];fn 冻(mut 亾:伨,一:F)->伨{亾[一/64]|=1<<(一%64);亾}impl 倁{fn 倩(&mut self,九:&I,仍:M<F>,侂:伨,丌:C,)->O{let l=self;let 丂=l.丂;let 仏=match 仍{None=>九.似(丂),Some(一)=>G::丵(一),}&l.伤;let
仏=仏.不(九.丙(丂));let mut 乆=[G::P;3];let 亂=F::from(九.丸().亯());乆[..亂].copy_from_slice(&九.佨(丂)[..亂]);for 一 in 仏.iter(){let 亂=F::from(九.丸().亯());let Some(丈)=乆[..亂].iter().position(|乵|乵.test(一))else{continue;};let
七=丈 as K+1;let 亘=10*C::from(七);if 丌+亘>l.丬{continue;}if l.伛>=僃{return false;}l.伛+=1;let mut 丄=九.clone();let 丘=L::井{七,x:(一%Y)as K,y:(一/Y)as K,};if!丄.乔(丘){continue;}l.path.push(丘);let
丨=冻(侂,一);l.兺(&丄,丨,丌+亘);let 儨=l.path.len()<l.亮&&丄.丝().is_none();let 儽=!儨||l.倩(&丄,Some(一),丨,丌+亘);l.path.pop();if!儽{return false;}}true}fn 兺(&mut self,丱:&I,丨:伨,丌:C){let
l=self;let 亿=1-l.丂;let 乮=倽(丱,亿);let 丕=l.久.丕-乮.丕;let 丅=l.久.丅-乮.丅;if 丕<=0&&丅<=0{return;}let 亖=l.久.亖-乮.亖;let 丢=丱.丢(l.丂)-l.丢;let 冿=丱.丝()==Some(乡::于(l.丂));let
业=if 冿{C::MAX/2}else{3*丕+丅+10*亖+2*丢-丌};if let Some(&串)=l.index.get(&丨){if 丌>=l.丳[串].丌{return;}}let 丮=份{丆:l.path.clone(),丌,丕,丅,亖,丢,业,};match l.index.get(&丨){Some(&串)=>l.丳[串]=丮,None=>{l.index.insert(丨,l.丳.len());l.丳.push(丮);}}}}fn
儡(j:&I,亮:F,丬:C,丐:F)->J<份>{主(j,亮,丬,丐).0}fn 主(j:&I,亮:F,丬:C,丐:F)->(J<份>,F){if j.丝().is_some()||亮==0||丐==0{return(J::new(),0);}let 丂=j.丟();let 亿=1-丂;let mut
但=倁{丂,伤:j.丙(亿)|j.丙(亿).且(),久:倽(j,亿),丢:j.丢(丂),亮,丬,伛:0,path:J::new(),丳:J::new(),index:HashMap::default(),};但.倩(j,None,[0;3],0);let 伛=但.伛;let mut 丳=但.丳;丳.sort_by(|a,b|b.业.cmp(&a.业).then(a.丌.cmp(&b.丌)));丳.truncate(丐);(丳,伛)}const
仄:C=1000000;const 侔:C=200;fn 偨(j:&I,q:F)->[C;5]{let 丁=j.丁(q);俌(j,q,侹(j,j.丅(q)&丁))}fn 俌(j:&I,q:F,亀:[C;3])->[C;5]{let 丁=j.丁(q);[j.三(q),3*j.丢(q),4*C::from(丁.count()),10*亀[0]+20*亀[1]+30*亀[2],10*C::from((j.乧()&丁).count()),]}fn
侹(j:&I,丕:G)->[C;3]{[1,2,3].map(|七|C::from((丕&j.仒(七)).count()))}fn 偺(j:&I,丕:G)->C{let 亀=侹(j,丕);10*亀[0]+20*亀[1]+30*亀[2]}fn 偈(j:&I,q:F,乙:G)->C{let 丐=j.三(q)+j.丢(q)+侔;倵(j,q,倢(j,q,乙,U[1-q],丐),)}fn
假(j:&I,q:F,乙:G)->(C,G){let 丬=j.三(q)+j.丢(q);let(为,丌)=兹(j,q,乙,丬,U[1-q],丬+侔,);(倵(j,q,丌),为)}fn 倵(j:&I,q:F,丌:C)->C{if 丌==乴{return C::MIN;}j.三(q)+j.丢(q)-丌}fn
佻(仡:C)->C{仡.clamp(-侔,0)}fn 儲(j:&I,q:F,乙:[G;2],)->(C,[C;2]){let 丛=1-q;儱(j,q,||{[偈(j,q,乙[0]),偈(j,丛,乙[1]),]})}fn 兛(j:&I,q:F,世:F)->O{let 丏=j.丙(q);let 三=j.三(q)+C::from(丏.count())+4*C::from((丏&j.丩()).count());let
丞=三.max(0)/10;let 亞=亞(世);if 丞+1>=亞.len()as C{return true;}let 丞=丞 as F;!(丏&亞[丞]).is_empty()||!(j.丅(q)&亞[丞+1]).is_empty()}fn 儛(j:&I,q:F)->O{if q!=j.丟()||j.丝().is_some(){return
false;}let 世=U[1-q];let 三=j.三(q);let 丞=三.max(0)/10;let 亞=亞(世);if 丞+1<亞.len()as C{let 丞=丞 as F;if(j.丙(q)&亞[丞]).is_empty()&&(j.丅(q)&亞[丞+1]).is_empty(){return
false;}}倣(j,q,true,世,三)!=乴}fn 亞(世:F)->&'static[G;2*Y-1]{static 傆:凁<[[G;2*Y-1];2]> =凁::new();let 仅=傆.get_or_init(||{let mut 万=[[G::P;2*Y-1];2];for(q,亞)in
万.iter_mut().enumerate(){let(兇,先)=(U[q]%Y,U[q]/Y);for 一 in 0..T{let d=(一%Y).abs_diff(兇)+(一/Y).abs_diff(先);for 儎 in 亞.iter_mut().skip(d){儎.丨(一);}}}万});&仅[F::from(世!=U[0])]}fn
儱(j:&I,q:F,亣:impl FnOnce()->[C;2],)->(C,[C;2]){let 以=[偨(j,q),偨(j,1-q)];倰(j,q,&以,亣)}fn 倰(j:&I,q:F,以:&[[C;5];2],亣:impl FnOnce()->[C;2],)->(C,[C;2]){let 丛=1-q;match
j.丝(){Some(乡::于(位))=>{return(if 位==q{仄}else{-仄},[0,0])}Some(乡::佔)=>return(0,[0,0]),None=>{}}let mut 业=以[0].iter().sum::<C>()-以[1].iter().sum::<C>();if
q==j.丟()&&兛(j,丛,U[q]){let mut 丄=j.clone();丄.佧();if 丄.丝().is_none()&&倣(&丄,丛,true,U[q],丄.三(丛))!=乴{业-=仄/2;}}let 亣=亣();(业+佻(亣[0])-佻(亣[1]),亣)}
