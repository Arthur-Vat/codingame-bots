// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 佂=u16;type Z=u32;type Q=u64;type 伜=u128;type 亿=i32;type C=i64;type 乸=f64;type M=bool;type 乧=String;type 乞=Instant;type K<T>=Vec<T>;type
O<T>=Option<T>;use std::cell::RefCell as 仒;use std::cmp::Ordering::Equal as 俑;use std::cmp::Ordering::Greater as 俒;use std::cmp::Ordering::Less as 俓;use
std::cmp::Reverse as 伝;use std::env::var as 冫;use std::sync::OnceLock as 冬;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const
傣:M=true;fn 儳(j:&I,一:F,俋:C,丹:G,乓:C)->M{let 丂=j.丟();let 丶=1-丂;let 倲=傣&&乓<=j.三(丶)+2*j.丢(丶).max(0);let 伛=G::一(一)|G::一(一).专();if!倲&&(伛&丹).is_empty(){return
false;}let(x,y)=亘(一);let mut 丰=j.clone();if!丰.乒(L::亙{x,y}){return false;}if 俊(&丰,丂)<俋{return true;}倲&&佛(&丰,丶,false,U[丂])>乓}const 働:J=2;const 僟:J=1;const
傒:J=2;const 傉:M=false;fn 偡(j:&I,丶:F)->[C;T]{儎(j,丶,乺(j,丶))}fn 倗(个:G,仮:&[C;T])->G{let 了=个.iter().map(|一|仮[一]).max();let mut 丑=G::P;for 一 in 个.iter(){if Some(仮[一])==了{丑.丧(一);}}丑}fn
儔(j:&I,丂:F,充:G,一:F)->M{let 伶=!j.丙(丂).test(一)&&!j.丙(1-丂).test(一);伶&&(G::一(一).专()&充.丐(j.丙(丂))).is_empty()}const 俪:F=4;const 侇:F=5;#[derive(Clone)]enum 丿{任(L),仔(K<L>),}impl
丿{fn 丆(&self)->&[L]{match self{丿::任(丘)=>std::slice::from_ref(丘),丿::仔(丆)=>丆,}}}fn 亘(一:F)->(J,J){((一%Y)as J,(一/Y)as J)}fn 儬(j:&I,万:&mut Vec<丿>){侩(j,万,Some((侇,俪)));}fn
侩(j:&I,万:&mut Vec<丿>,侴:O<(F,F)>){万.clear();if j.丝().is_some(){return;}let 丂=j.丟();let 亁=j.丷().京();let mut 久=[G::P;4];let 伩=j.佞(丂);for 七 in 1..=亁{久[F::from(七)]=伩[F::from(七)-1];}for
丒 in j.亡().iter(){let Some((两,七))=j.仦(丒)else{continue;};let 丞=G::一(丒).专()&久[F::from(七)];for 九 in 丞.iter(){let(x,y)=亘(九);万.push(丿::任(L::亥{两,x,y}));}}let
三=j.三(丂);let 丁=j.丁(丂);let 丮=j.伵(丂);let 冕=match 働{0=>丮,1=>{let 伧=j.map().丗.丐(丁).专()&丁;丮.丐(丁)|伧}_=>丮.丐(丁),};for 七 in 1..=亁{let 上=10*C::from(七);if 三<上{break;}let
mut 且=冕&久[F::from(七)];for 兇 in 1..七{且=且.丐(久[F::from(兇)]);}let 兿=傉&&七==1&&j.乁()>=伡;for 一 in 且.iter(){if 兿&&儔(j,丂,久[1],一){continue;}let(x,y)=亘(一);万.push(丿::任(L::亓{七,x,y}));}}if
三>=亳{let 乀=j.丙(丂)&丮&j.仚();if j.丷().佑(){let mut 个=乀&j.map().个;if 个.count()>=2{个=倗(个,&偡(j,1-丂));}for 一 in 个.iter(){let(x,y)=亘(一);万.push(丿::任(L::亴{x,y}));}}if
j.丷().伤(){let 伧=j.map().丗.丐(j.丙(丂)).专();let 且=(乀&伧).丐(j.map().个);let 丹=丹(j,1-丂);let 俋=C::from((丹&j.丁(丂)).count());let 乓=佛(j,1-丂,false,U[丂]);let 乎={G::P};for
一 in 且.iter().filter(|&一|{let 伛=G::一(一)|G::一(一).专();!(伛&乎).is_empty()||儳(j,一,俋,丹,乓)}){let(x,y)=亘(一);万.push(丿::任(L::亙{x,y}));}}}let 儲=match 僟{1=>亳,2=>10,_=>C::MAX,};if
三>=儲{let 丹=丹(j,1-丂);let 伶=j.map().丗.丐(j.丙(丂)|j.丙(1-丂));for 丒 in(j.亡()&丹).iter(){let Some((两,七))=j.仦(丒)else{continue;};let 丞=G::一(丒).专()&久[F::from(七)]&伶;let(侧,侨)=亘(丒);let
伈={if j.map().个.test(丒){continue;}L::亙{x:侧,y:侨}};for 九 in 丞.iter(){let(x,y)=亘(九);万.push(丿::仔(vec![L::亥{两,x,y},伈]));}}}if 三>=亳&&j.丷().伤(){儥(j,&久,万);}if
let Some((侰,丏))=侴{for 中 in 倚(j,侰,三,丏){if 中.丆.len()>1{万.push(丿::仔(中.丆));}}}if let Some(乓)=依(j,U[1-丂],三){if 乓.丆.len()>1{万.push(丿::仔(乓.丆));}}}fn 儥(j:&I,久:&[G;4],万:&mut
Vec<丿>){let 丂=j.丟();let 丶=1-丂;let 丹=丹(j,丶);let 並=j.丙(丂);let 世=j.丙(丶);let 伧=世.专();let 个=j.map().个;for 丒 in(j.亡()&丹&j.丁(丂)).iter(){if 个.test(丒){continue;}let
Some((两,七))=j.仦(丒)else{continue;};let 僼=j.map().乕(丒,U[丶]);let 丞=G::一(丒).专()&久[F::from(七)];let(侧,侨)=亘(丒);for 九 in 丞.iter(){let 侗=match 傒{1=>並.test(九)&&j.map().乕(九,U[丶])>僼,2=>並.test(九)&&伧.test(九),_=>並.test(九)||(世.test(九)&&九!=U[丶]),};if!侗{continue;}let(x,y)=亘(九);万.push(丿::仔(vec![L::亥{两,x,y},L::亙{x:侧,y:
侨},]));}}}const 俳:F=1<<10;const 侒:F=40;type 傑=([Q;侒],K<仹>);thread_local!{static 俗:RefCell<K<O<傑>>> =RefCell::new(vec![None;俳]);}fn 倚(j:&I,享:F,丬:C,丏:F)->K<仹>{let(亻,hash)=亻(j,享,丬,丏);let
乣=(hash as F)&(俳-1);let 仈=俗.with(|c|match&c.borrow()[乣]{Some((k,串))if*k==亻=>Some(串.clone()),_=>None,});if let Some(串)=仈{return 串;}let 串=儐(j,享,丬,丏);俗.with(|c|c.borrow_mut()[乣]=Some((亻,串.clone())));串}fn
亻(j:&I,享:F,丬:C,丏:F)->([Q;侒],Q){let 丂=j.丟();let 亼=1-丂;let 偦=j.丅(丂).丐(j.丁(丂));let 亨=j.丅(亼)|偦;let mut k=[0u64;侒];let mut i=0;let mut 乢=|b:G|{k[i..i+3].copy_from_slice(&b.亾());i+=3;};乢(j.丙(亼));乢(j.丁(亼));乢(j.丅(亼));for
七 in 1..=3u8{乢(j.仏(七)&亨);}乢(j.丨());乢(j.乥());乢(j.丙(丂));乢(j.丁(丂));乢(偦);乢(j.map().丗);k[36]=j.三(丂)as Q;k[37]=j.丢(丂)as Q;k[38]=丬 as Q;let 丝=match j.丝(){None=>0,Some(也::佇)=>1,Some(也::亍(佀))=>2+佀
as Q,};k[39]=丂 as Q|(j.丷()as Q)<<2|丝<<8|(享 as Q)<<16|(丏 as Q)<<32;let mut h:Q=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
伡:Z=8;const 俬:J=2;const 僫:C=6;fn 再(j:&I,q:F,並:G,世:G)->C{let(世,並)=(C::from(世.count()),C::from(並.count()));{return 僫*(世-並)/4;}}fn 乺(j:&I,q:F)->G{侷(j,q,俬)}fn
侷(j:&I,q:F,丒:J)->G{let mut 乺=G::P;if 丒>3{return 乺;}for 七 in 丒.max(1)..=3{乺|=j.仏(七);}乺&j.丅(q)&j.丁(q)}fn 丹(j:&I,乛:F)->G{let 丬=j.三(乛)+j.丢(乛);全(j,乛,乺(j,乛),丬)}fn
仇(j:&I,q:F)->G{丹(j,1-q)&j.丁(q)}fn 俊(j:&I,q:F)->C{C::from(仇(j,q).count())}const 俫:C=3;fn 兌(且:C)->C{且/俫}const 傿:C=60;fn 丨(j:&I,q:F,仇:G)->C{let 丁=j.丁(q);let
仭=j.丨()&丁;let safe=C::from(仭.丐(仇).count());let 乎=C::from((仭&仇).count());let 且=C::from(丁.count());let 倄=if j.乁()<=傎{且/傍+傌}else{兌(且)};倄*safe+倄*傿*乎/100}fn
偩(j:&I,q:F)->C{{return 0;}}const 傎:Z=15;const 傌:C=4;const 傍:C=俫;const 僚:C=2;const 僛:J=2;fn 偳(j:&I,q:F)->C{let 丁=j.丁(q);let 丶={j.丁(1-q)};let 丈=係(丁,丶,q,俸);let
仈=俷.with(|乹|{let 乣=&乹.borrow()[丈];(乣.0==丁&&乣.1==丶&&乣.2==q as J+1).then_some(乣.3)});if let Some(下)=仈{return 下;}let 下={冢(j,q,丁,丶)};俷.with(|乹|乹.borrow_mut()[丈]=(丁,丶,q
as J+1,下));下}fn 係(丁:G,丛:G,q:F,养:F)->F{let[a,b,c]=丁.亾();let[e,f,g]=丛.亾();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^q
as Q).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;(hash as F)&(养-1)}fn 冢(j:&I,q:F,丁:G,丶:G)->C{let 丳=U[q];if!丁.test(丳){return 0;}let 中=佲(丁).丐(G::一(丳));if
中.is_empty(){return 0;}let 丗=j.map().丗;let mut 丮=丶&丗;for _ in 0..僛{丮=(丮|丮.专())&丗;}let 乴=中&丮;if 乴.is_empty(){return 0;}let 丈=係(丁,乴,q,俦);let 仈=俥.with(|乹|{let
乣=&乹.borrow()[丈];(乣.0==丁&&乣.1==乴&&乣.2==q as J+1).then_some(乣.3)});if let Some(下)=仈{return 下;}let 下=側(丁,丳,乴);debug_assert_eq!(下,冣(丁,丳,丮));俥.with(|乹|乹.borrow_mut()[丈]=(丁,乴,q
as J+1,下));下}const 俸:F=1<<15;const 俦:F=1<<12;thread_local!{static 俷:仒<K<(G,G,J,C)>> =仒::new(vec![(G::P,G::P,0,0);俸]);static 俥:仒<K<(G,G,J,C)>> =仒::new(vec![(G::P,G::P,0,0);俦]);}fn
佲(丁:G)->G{let n=丁.佷();let s=丁.佸();let e=丁.偛();let w=丁.停();let 兒=e.佷();let 兕=w.佷();let 关=e.佸();let 冈=w.佸();let 儼=[n&兒&e,e&关&s,s&冈&w,w&兕&n];let 仑=|a:G,b:G|(a|b).丐(a&b);let
俽=|[a,b,c,d]:[G;4]|{let(偕,倇)=(仑(a,b),a&b);let(偖,倉)=(仑(c,d),c&d);let t=偕&偖;let 倈=仑(倇,倉);(仑(偕,偖),仑(倈,t),(倇&倉)|(t&倈))};let(儴,倭,儵)=俽([n,e,s,w]);let(儚,倞,儛)=俽(儼);let
倁=儚.丐(儴);let 偹=仑(倭,倞);let 儑=仑(偹,倁);let 僽=倞.丐(倭)|倁.丐(偹);let 儒=仑(仑(儵,儛),僽);丁&(儑|儒)}fn 冣(丁:G,丳:F,丮:G)->C{if!丁.test(丳){return 0;}let 严=(佲(丁)&丮).丐(G::一(丳));let
下=側(丁,丳,严);debug_assert_eq!(下,冤(丁,丳,丮));下}fn 側(丁:G,丳:F,mut 严:G)->C{if!丁.test(丳){return 0;}let 乮=丁.count();let mut 乴=0i64;let mut 了=0i64;let mut 俼=|丫:G|{let
中=C::from(乮-1-丫.count());if 中>0{乴+=4;了=了.max(4*中);}};let mut 丯=G::一(丳);while!严.is_empty(){let 亀=(丯.专()&丁).丐(丯);if 亀.is_empty(){for _ in 严.iter(){俼(丯);}break;}for
v in(亀&严).iter(){let 乗=丁.丐(G::一(v));let mut 丫=丯;loop{let 丄=(丫|丫.专())&乗;if 丄==丫{break;}丫=丄;}俼(丫);}严=严.丐(亀);丯|=亀;}(乴+了)/4}fn 冤(丁:G,丳:F,丮:G)->C{if!丁.test(丳){return
0;}let 乮=丁.count();let mut 乴=0i64;let mut 了=0i64;for v in(佲(丁)&丮).iter(){if v==丳{continue;}let 乗=丁.丐(G::一(v));let mut 丫=G::一(丳);loop{let 丄=(丫|丫.专())&乗;if
丄==丫{break;}丫=丄;}let 中=C::from(乮-1-丫.count());if 中>0{乴+=4;了=了.max(4*中);}}(乴+了)/4}fn 具(j:&I,q:F)->C{僚*(偳(j,1-q)-偳(j,q))}const 傇:C=4;const 傆:C=0;const 傈:C=0;#[derive(Clone,Copy,PartialEq)]struct
亵{all:G,从:G,价:G,}impl 亵{fn 仟(j:&I,乛:F)->亵{{return 亵{all:G::P,从:G::P,价:G::P,};}}fn 上(&self,且:G)->C{10*C::from((self.all&且).count())+10*C::from((self.从&且).count())+10*C::from((self.价&且).count())}}fn
値(丁:G,丳:F,仇:G,丅:亵)->C{if!丁.test(丳){return 0;}let 严=(佲(丁)&仇).丐(G::一(丳));if 严.is_empty(){return 0;}let 丈=係(丁,严|丅.all,丳.min(1),俙);let 仈=俘.with(|乹|{let 乣=&乹.borrow()[丈];(乣.0==丁&&乣.1==严&&乣.2==丅).then_some(乣.3)});if
let Some(下)=仈{return 下;}let 下=兎(丁,丳,严,丅);俘.with(|乹|乹.borrow_mut()[丈]=(丁,严,丅,下));下}const 俙:F=1<<12;const 僄:(G,G,亵,C)=(G::P,G::P,亵{all:G::P,从:G::P,价:G::P,},-1,);thread_local!{static
俘:仒<K<(G,G,亵,C)>> =仒::new(vec![僄;俙]);}fn 兎(丁:G,丳:F,mut 严:G,丅:亵)->C{let 亖=|佩:G|{傇*C::from(佩.count())+4*傈*丅.上(佩)/100};let mut 了=0i64;let mut 丯=G::一(丳);while!严.is_empty(){let
亀=(丯.专()&丁).丐(丯);if 亀.is_empty(){for v in 严.iter(){了=了.max(亖(丁.丐(丯|G::一(v))));}break;}for v in(亀&严).iter(){let 乗=丁.丐(G::一(v));let mut 丫=丯;loop{let 丄=(丫|丫.专())&乗;if
丄==丫{break;}丫=丄;}了=了.max(亖(乗.丐(丫)));}严=严.丐(亀);丯|=亀;}了}fn 儏(j:&I,q:F,並:G,世:G)->C{let 乵=|乛:F|{if 乛==j.丟(){100}else{傆}};let 丶=1-q;let 亞=if 乵(q)==0{0}else{値(j.丁(丶),U[丶],世,亵::仟(j,丶),)};let
兆=if 乵(丶)==0{0}else{値(j.丁(q),U[q],並,亵::仟(j,q),)};(亞*乵(q)-兆*乵(丶))/400}const 傪:C=25;fn 儾(j:&I,q:F,並:G,世:G)->C{let 俻=j.丟();let(且,冞)=if 俻==q{(世,1-q)}else{(並,q)};let
亱=j.丅(冞)&且;let 七=(1..=3u8).rev().find(|&七|!(亱&j.仏(七)).is_empty());let 下=七.map_or(0,|七|傪*10*C::from(七)/100);if 俻==q{下}else{-下}}fn 倛(j:&I,q:F)->C{if j.三(q)+j.丢(q)>=0{return
0;}偰(j,j.丅(q)&j.丁(q))}const 傴:C=15;const 僳:[C;2]=[3,1];const 僱:[C;2]=[4,20];fn 佮(j:&I,q:F)->[C;3]{侲(j,j.丅(q)&j.丁(q))}#[cfg(any(test,feature="analysis"))]fn
冱(j:&I,q:F)->C{俅(佮(j,q))}fn 俅([_,偯,价]:[C;3])->C{let 倂=|七:F|(3-僳[七])*僱[七];-傴*偯+倂(0)*偯+倂(1)*价}const 傢:C=0;const 傥:C=3;const 傤:C=100;fn 偢(伐:C)->C{if 伐<0{return
0;}傢+傥*伐.min(傤)/2}const 侍:J=2;const 俤:C=1;const 俣:C=3;const 傧:J=3;fn 仉(j:&I,q:F)->C{let 丗=j.map().丗;let mut 丅=G::P;for 七 in 1..=傧.min(3){丅|=j.仏(七);}let
丅=丅&j.丅(q)&j.丁(q);if 丅.is_empty(){return 0;}let mut 仐=丗.丐(j.丙(q));let mut 亨=G::P;let mut 丞=0;for 乕 in 1..=俣{仐=(仐|仐.专())&丗;let 人=(丅&仐).丐(亨);丞+=(乕-1)*C::from(人.count());亨|=人;if
亨==丅{return 俤*丞;}}丞+=俣*C::from(丅.丐(亨).count());俤*丞}const 僦:C=1;const 僣:Z=7;const 僢:C=2;const 僤:M=false;const 僥:C=0;fn 佻(j:&I,q:F)->C{冇(j,q,(僦,僣,僢,僤,僥),)}fn
冇(j:&I,q:F,(东,丒,仂,伈,偆):(C,Z,C,M,C),)->C{if 东==0||j.乁()<丒{return 0;}let 丗=j.map().丗;let mut 丅=j.丅(q)&j.丁(q)&j.仏(1);if 伈{let mut 丮=j.丅(1-q);for _ in 0..2{丮=(丮|丮.专())&丗;}丅=丅.丐(丮);}if
丅==G::P{return 0;}let 偬=j.亅(q,1).丐(j.丙(q));let 兮=j.丙(q)|偬;let mut 仐=偬;let mut 亨=G::P;let mut 丞=0;let mut 假=0;for 乕 in 1..仂{仐=(仐|仐.专())&兮;let 人=(丅&仐).丐(亨);丞+=(乕-1)*C::from(人.count());if
乕==1&&偆!=0&&q==j.丟(){假=C::from((人&j.亡()).count());}亨|=人;if 亨==丅{break;}}丞+=(仂-1)*C::from(丅.丐(亨).count());东*丞+偆*假}fn 仅(j:&I,q:F)->C{{return 0;}}fn 倘(j:&I,q:F)->C{{return
0;}}fn 偠(j:&I,q:F,仇:G)->C{{return 0;}}const 催:C=4;const 傭:C=4;#[cfg(any(test,feature="analysis"))]fn 伔(j:&I,q:F)->C{if j.乁()<伡{return 0;}偃(佮(j,q))}fn 偂(j:&I,乿:[C;3])->C{if
j.乁()<伡{return 0;}偃(乿)}fn 偃([兛,_,_]:[C;3])->C{傭*(兛-催).max(0)}const 僴:C=8;fn 习(j:&I,q:F)->(G,G){let 丁=j.丁(q);let 亩=丁&j.丙(1-q).专();let 乥=j.乥()&丁;(亩,亩&(乥|乥.专()))}fn
偲(j:&I,q:F)->C{if(j.乥()&j.丁(q)).is_empty(){return 0;}僴*C::from(习(j,q).1 .count())}const 傘:C=4;const 傗:C=0;const 備:Z=14;const 傖:C=2;fn 仸(j:&I,q:F)->C{{return
0;}}struct 俢{丗:G,乾:G,乩:G,}thread_local!{static 傚:仒<O<俢>> =const{仒::new(None)};}fn 儮(j:&I)->(G,G){傚.with(|一|{let mut 书=一.borrow_mut();let 丗=j.map().丗;if
书.as_ref().is_none_or(|z|z.丗!=丗){let 仵=仵(j);let mut 乾=G::P;for c in 丗.iter(){if 仵[c]<=傖{乾.丧(c);}}*书=Some(俢{丗,乾,乩:佫(j),});}书.as_ref().map_or((G::P,G::P),|z|(z.乾,z.乩))})}fn
井(j:&I,q:F)->C{if j.乁()>備{return 0;}let(乾,乩)=儮(j);let mut 乮=0;let 丵=|乲:G|C::from(乲.count());let(举,世)=(j.丁(q),j.丁(1-q));乮+=傘*(丵(举&乾)-丵(世&乾));乮+=傗*(丵(举&乩)-丵(世&乩));乮}fn
儩(j:&I,q:F)->C{{return 0;}}const 傯:C=20;const 傰:O<Z> =Some(45);const 傮:O<Z> =Some(30);fn 倨(j:&I,q:F)->C{let 价=j.丅(q)&j.丁(q)&j.仏(3);C::from((价&j.丁(1-q).专()).count())}fn
儿(j:&I,q:F)->C{let 乀=j.map().丗.丐(j.丙(0)|j.丙(1)).count();let 乎=|儫:O<Z>|儫.is_some_and(|僻|乀<=僻);let mut 仲=0;if 乎(傰){仲+=倨(j,q);}if 乎(傮){仲-=倨(j,1-q);}傯*仲}const
佌:F=17;const 僵:O<C> =Some(1000);const 俹:[C;佌]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const 俯:(Z,Z)=(5,15);const 俰:[C;佌]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const
像:M={let mut i=0;let mut 倝=false;while i<佌{倝|=俰[i]!=俹[i];i+=1;}倝};fn 亗(佾:C,仩:C)->C{if 仩==100{佾}else{佾*仩/100}}fn 儞(j:&I,q:F)->C{let(亻,hash)=償(j,q);let 乣=(hash
as F)&(俟-1);let 仈=俞.with(|乹|{let 乹=乹.borrow();let(k,v)=&乹[乣];(*k==亻).then_some(*v)});if let Some(下)=仈{return 下;}let 与=j.乁();let 予=if 像&&(俯.0..=俯.1).contains(&与){&俰}else{&俹};let
下=儠(j,q,予);俞.with(|乹|乹.borrow_mut()[乣]=(亻,下));下}const 俟:F=1<<12;const 佈:F=45;thread_local!{static 俞:仒<K<([Q;佈],C)>> =仒::new(vec![([Q::MAX;佈],0);俟]);}fn
償(j:&I,q:F)->([Q;佈],Q){let mut k=[0u64;佈];let mut i=0;let mut 乢=|b:G|{k[i..i+3].copy_from_slice(&b.亾());i+=3;};for s in 0..2{乢(j.丙(s));乢(j.丁(s));乢(j.丅(s));}for
七 in 1..=3u8{乢(j.仏(七));}乢(j.丨());乢(j.乥());乢(j.亡());乢(j.map().丗);乢(j.map().个);k[39]=j.三(0)as Q;k[40]=j.三(1)as Q;k[41]=j.丢(0)as Q;k[42]=j.丢(1)as Q;k[43]=(q
as Q)|(j.丟()as Q)<<2|(j.丷()as Q)<<4|Q::from(j.乁())<<8;let 丝=match j.丝(){None=>0,Some(也::佇)=>1,Some(也::亍(佀))=>2+佀 as Q,};k[44]=丝;let mut h:Q=0;for&i in&傟{h=h.wrapping_add(k[i].wrapping_mul((2*i
as Q+1).wrapping_mul(0x9e3779b97f4a7c15)),);}h=(h^(h>>31)).wrapping_mul(0x517cc1b727220a95);(k,h^(h>>29))}const 傟:[F;29]=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,27,28,29,30,31,32,39,40,41,42,43,];#[inline(always)]fn
儠(j:&I,q:F,w:&[C;佌])->C{let 乺=[侷(j,q,侍),侷(j,1-q,侍),];let 倩=俬==侍;let mut 侽=[G::P;2];let 乿=[佮(j,q),佮(j,1-q)];let 仠=[俁(j,q,乿[0]),俁(j,1-q,乿[1]),];let(业,亠)=if
倩{倢(j,q,&仠,||{let(並,兝)=倹(j,q,乺[0]);let(世,冋)=倹(j,1-q,乺[1]);侽=[兝,冋];[並,世]})}else{儢(j,q,乺)};let 偣=偢(亠[0])-偢(亠[1]);if j.丝().is_some(){return 业+偣;}let 业=match
僵{Some(偋)if 儋(j,j.丟())=>{let 业=if q==j.丟()&&业<=-仁/4{业+仁/2}else{业};if q==j.丟(){业+偋}else{业-偋}}_=>业,};let mut 业=业+亗(偣,w[6]);if w[..6].iter().any(|&x|x!=100){for(i,&仩)in
w.iter().enumerate().take(5){let 佱=仠[0][i]-仠[1][i];业+=亗(佱,仩)-佱;}let 偌=佳(亠[0])-佳(亠[1]);业+=亗(偌,w[5])-偌;}let(並,世)=if 倩{(侽[1]&j.丁(q),侽[0]&j.丁(1-q),)}else{(仇(j,q),仇(j,1-q))};业-佻(j,q)+佻(j,1-q)-仅(j,q)+仅(j,1-q)-倘(j,q)+倘(j,1-q)-偂(j,乿[0])+偂(j,乿[1])-偩(j,q)+偩(j,1-q)+偠(j,q,並)-偠(j,1-q,世)+亗(-2*倛(j,q)+2*倛(j,1-q),w[
7])+亗(具(j,q),w[8])+亗(俅(乿[0])-俅(乿[1]),w[9],)+亗(-仉(j,q)+仉(j,1-q),w[10])+亗(再(j,q,並,世),w[11])+亗(丨(j,q,並)-丨(j,1-q,世),w[12],)+亗(偲(j,q)-偲(j,1-q),w[13])+亗(井(j,q),w[14])+亗(仸(j,q),w[15])+亗(儩(j,q),w[16])+儿(j,q)+儏(j,q,並,世)+儾(j,q,並,世)}const
傾:Z=16;const 傩:J=0;const 傏:J=0;const 傐:Z=20;const 僝:J=0;fn 倣(与:Z)->M{(伡..=傐).contains(&与)}fn 儺(与:Z)->M{(伡..=傾).contains(&与)}fn 兰(j:&I)->G{let 丂=j.丟();(j.丁(丂)&j.仚()&j.map().个).丐(丹(j,1-丂))}fn
儍(j:&I)->O<F>{let 个=兰(j);if 个.is_empty(){return None;}let 仮=偡(j,1-j.丟());倗(个,&仮).iter().next()}fn 冀(j:&I)->(I,K<L>){let mut 丰=j.clone();let mut 丨=K::new();{return(丰,丨);}}fn
儻(j:&I)->(I,K<L>){let mut 丰=j.clone();let mut 丨=K::new();{return(丰,丨);}}fn 兴(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 佒(j:&I,丆:&[L])->O<I>{let
mut 丄=j.clone();丆.iter().all(|&c|丄.乒(c)).then_some(丄)}fn 冓(j:&I,丌:&[L])->K<L>{let 丂=j.丟();let mut 丌=丌.to_vec();for i in 0..丌.len(){if!matches!(丌[i],L::亙{..}){continue;}let
mut 偷=丌.clone();偷.remove(i);let(Some(偶),Some(偸))=(佒(j,&丌),佒(j,&偷))else{continue;};if 俊(&偸,丂)>俊(&偶,丂)||佛(&偸,1-丂,false,U[丂])<佛(&偶,1-丂,false,U[丂]){continue;}let
Some(乐)=佒(j,&丌[..i]).and_then(|丱|儍(&丱))else{continue;};let(x,y)=亘(乐);let mut 丽=丌.clone();丽[i]=L::亴{x,y};if 佒(j,&丽).is_some(){丌=丽;}}丌}struct 僩{冲:僰,丅:K<(Z,F,[J;傫])>,}const
佃:F=1;const 僓:F=0;const 俜:O<F> =None;const 傊:乸=2000.0;#[derive(Clone,Copy,PartialEq)]enum 二{仿,但,信,}#[derive(Clone,Copy)]struct 佊{乵:Z,于:F,仡:F,仱:二,乀:M,}const
僁:乸=1000.0;const 傕:伜=50;const 傳:乸=4000.0;const 傲:O<佊> =Some(佊{乵:100,于:2,仡:2,仱:二::仿,乀:true,});const 僃:O<(C,F)> =Some((15,99));const 傼:F=8*佃;const 僒:F=3*佃;const
債:F=56*佃;const 傅:F=F::MAX;const 僗:(F,F)=(7,8);const 僔:Q=300*佃 as Q;const 傄:乸=0.75;const 傞:O<Z> =Some(6);const 傜:M=false;const 傛:C=10;const 傝:Z=6;#[derive(Clone,Copy)]struct
乘{乜:O<乞>,丸:O<乞>,乔:O<乞>,亐:Q,}#[derive(Default)]struct 位{丆:K<L>,侠:F,亷:Q,丠:F,丣:F,倍:F,亸:F,业:O<C>,么:M,偧:M,伺:F,}#[derive(Clone)]struct 乽{丆:K<L>,伫:C,}struct 亦{丆:K<L>,両:I,first:O<Q>,不:O<K<乽>>,}type
仺=HashMap<Q,C,BuildHasherDefault<侊>>;struct 份{丂:F,义:M,丏:乘,亷:Q,伉:仺,仢:O<K<丿>>,佺:M,乖:O<伞>,伄:(F,F),亱:K<(F,C)>,}const 僡:C=0;const 僐:C=25;const 偿:M=true;const
偾:M=false;const 偽:O<J> =None;fn 亱(j:&I,丂:F)->K<(F,C)>{j.丅(1-丂).iter().filter_map(|一|{j.仦(一).map(|(_,七)|(一,10*C::from(七)))}).collect()}fn 八(亱:&[(F,C)],両:&I,丂:F)->C{let(並,世)=(両.丙(丂),両.丁(1-丂));亱.iter().filter(|&&(一,_)|並.test(一)||!世.test(一)).map(|&(_,上)|上).sum()}fn
儂(j:&I,丠:&[乽],万:&mut Vec<丿>){let 仡=丠.iter().map(|乍|乍.丆.as_slice());儃(j,仡,(偿,偾,偽),万,);}fn 儃<'a>(j:&I,仡:impl Iterator<Item=&'a[L]>,(乥,专,七):(M,M,O<J>),万:&mut
Vec<丿>,){let 丂=j.丟();let 举=j.丁(丂);let mut 伯=G::P;for 乍 in 仡{for 丘 in 乍{if let L::亓{x,y,..}|L::亥{x,y,..}=*丘{let 一=F::from(y)*Y+F::from(x);if 举.test(一){伯|=G::一(一);}}}}if
伯.is_empty(){return;}let 乀=j.仚()&举;let 三=j.三(丂);let 偍=|丘:L,万:&mut Vec<丿>|{if!万.iter().any(|a|a.丆()==[丘]){万.push(丿::任(丘));}};if 乥&&三>=亳&&j.丷().伤(){let mut
且=伯;if 专{且|=伯.专();}for 一 in(且&乀).丐(j.map().个).iter(){let(x,y)=亘(一);偍(L::亙{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.丷().京()){if 三>=10*C::from(七){for 一
in(伯&乀).iter(){let(x,y)=亘(一);偍(L::亓{七,x,y},万);}}}}fn 侙(j:&mut I,丆:&[L])->M{丆.iter().all(|&丘|j.乒(丘))}fn 亟(丆:&[L])->Q{let mut hash:Q=0xcbf29ce484222325;for
丘 in 丆{let(亏,a,b,c)=match*丘{L::亥{两,x,y}=>(1,Q::from(两),x,y),L::亓{七,x,y}=>(2,Q::from(七),x,y),L::亴{x,y}=>(3,0,x,y),L::亙{x,y}=>(4,0,x,y),};let 交=亏|a<<8|Q::from(b)<<40|Q::from(c)<<48;hash=(hash^交).wrapping_mul(0x0100000001b3);}hash}fn
侕(両:&I,乍:&[L])->I{俇(&侖(両),乍)}fn 侖(両:&I)->I{let mut 丄=両.clone();丄.佝();丄}fn 俇(与:&I,乍:&[L])->I{let mut 丄=与.clone();for&丘 in 乍{丄.乒(丘);}丄.佝();丄}fn 仛(j:&I)->O<K<L>>{let
丂=j.丟();let 丕=U[1-丂];let 会=|丽:&I|丽.丝()==Some(也::亍(丂));for 一 in j.亡().iter(){if j.map().乕(一,丕)!=1{continue;}let Some((两,_))=j.仦(一)else{continue;};let(x,y)=亘(丕);let
丘=L::亥{两,x,y};let mut 丽=j.clone();if 丽.乒(丘)&&会(&丽){return Some(vec![丘]);}}let 乓=依(j,丕,j.三(丂))?;let mut 丽=j.clone();(侙(&mut 丽,&乓.丆)&&会(&丽)).then_some(乓.丆)}fn
円(j:&I,q:F,乯:C)->M{let 上=倔(j,q,j.丅(q),U[1-q]);上!=乱&&j.三(q)+乯*j.丢(q)>=上}fn 偨(j:&I)->M{let 丂=j.丟();{return false;}}impl 份{fn 倅(&self,両:&I)->M{self.佺&&両.丝()!=Some(也::亍(self.丂))&&!円(両,self.丂,僡)}fn
亇(&self)->M{self.亷>=self.丏.亐||self.丏.乜.is_some_and(|t|乞::now()>=t)}fn 业(&mut self,両:&I,丠:&[乽],伨:C)->C{self.亷+=1;self.佴(両,丠,伨)}fn 佴(&self,両:&I,丠:&[乽],伨:C)->C{let
l=self;if 両.丝()==Some(也::亍(l.丂)){return 仁;}let 仄=l.仄(両);if 丠.is_empty(){return l.下(両).saturating_add(仄);}let 伨=伨.saturating_sub(仄);let mut 仪=C::MAX;let
与=侖(両);for 乍 in 丠{仪=仪.min(l.下(&俇(&与,&乍.丆)));if 仪<=伨{break;}}仪.saturating_add(仄)}fn 仄(&self,両:&I)->C{if self.亱.is_empty(){return 0;}八(&self.亱,両,self.丂)*僐/100}fn
下(&self,j:&I)->C{let 体=儞(j,self.丂);match&self.乖{Some(乖)if j.丝().is_none()=>体+乖.佾(j,self.丂),_=>体,}}fn 佹(&self,丳:&I,乇:&I)->O<僩>{{None}}fn 俾(&self,乨:&mut
Vec<丿>){if let Some(乖)=&self.乖{for 兡 in&乖.伺{乨.push(丿::仔(兡.clone()));}}}#[allow(clippy::too_many_arguments)]fn 兠(&mut self,乇:&I,伃:C,乨:&[丿],乌:&[(C,F)],乪:&mut[M],丠:&[乽],伆:&mut
仺,侯:M,)->(O<(F,I,C)>,M){let mut 丑=None;let mut 佔=伃;for&(佭,丈)in 乌{if 乪[丈]{continue;}if 侯&&佭!=C::MAX&&佭<=佔-伃{return(丑,true);}if self.亇(){return(丑,false);}乪[丈]=true;let
丆=乨[丈].丆();let mut 丄=乇.clone();if!侙(&mut 丄,丆)||self.倅(&丄){伆.insert(亟(丆),C::MIN/4);continue;}let 业=self.业(&丄,丠,佔);伆.insert(亟(丆),业-伃);if 业>佔{佔=业;丑=Some((丈,丄,业));}}(丑,false)}fn
佗(&mut self,丳:&I,丠:&[乽],伥:&[Q],儉:M)->亦{let l=self;let mut first=None;let mut 乇=丳.clone();let mut 丆=K::new();let mut 伃=l.业(&乇,丠,C::MIN);let mut 伆=仺::default();let
mut 乨=K::new();let mut 乌=K::new();let mut 丞=0usize;while 乇.丝().is_none()&&!l.亇(){if 丆.is_empty()&&儉{match&l.仢{Some(仢)=>乨.clone_from(仢),None=>{let 侴=if
l.义{(侇,俪)}else{僗};侩(&乇,&mut 乨,Some(侴));if let Some(乖)=l.乖.as_ref().filter(|g|g.兗){乨.push(丿::仔(乖.丌.clone()));}l.俾(&mut 乨);l.仢=Some(乨.clone());}}}else{if
丞<傅{儬(&乇,&mut 乨);}else{侩(&乇,&mut 乨,None);}l.俾(&mut 乨);}儂(&乇,丠,&mut 乨);let 佹=l.佹(丳,&乇);乌.clear();for(丈,产)in 乨.iter().enumerate(){let k=亟(产.丆());let 佭=伆.get(&k).or(l.伉.get(&k)).copied();乌.push((佭.unwrap_or(C::MAX),丈));}let
mut 侼=false;if!侼{乌.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乪=vec![false;乨.len()];if 丆.is_empty(){for(丈,产)in 乨.iter().enumerate(){乪[丈]=伥.contains(&亟(产.丆()));}}let
mut 丑=None;for 侯 in[true,false]{let(串,兺)=l.兠(&乇,伃,&乨,&乌,&mut 乪,丠,&mut 伆,侯,);丑=串;if 丑.is_some()||!兺{break;}}let Some((丈,丄,业))=丑 else{break;};if 丆.is_empty(){first=Some(亟(乨[丈].丆()));}丆.extend_from_slice(乨[丈].丆());乇=丄;伃=业;丞+=1;}for(k,亞)in
伆{let 倯=l.伉.entry(k).or_insert(亞);*倯=(*倯).max(亞);}亦{丆,両:乇,first,不:None,}}fn 仡(&self,丄:&I)->K<K<L>>{let mut 万=K::new();if 丄.丝().is_some(){return 万;}let
义=丄.丟();let 三=丄.三(义);if let Some(乓)=依(丄,U[self.丂],三){万.push(乓.丆);}for 中 in 倚(丄,侇+僓,三,僒){万.push(中.丆);}let mut 倪=K::new();儰(丄,&mut 倪);万.push(倪);let mut 世=份{丂:义,义:true,丏:乘{亐:僔,..self.丏},亷:0,伉:仺::default(),仢:None,佺:false,乖:None,伄:(0,0),亱:K::new(),};万.push(世.佗(丄,&[],&[],true).丆);万.retain(|丆|!丆.is_empty()
);万}fn 俿(&self,両:&I)->K<乽>{let 与=侖(両);self.仡(&与).into_iter().map(|丆|{let 伫=self.下(&俇(&与,&丆));乽{丆,伫}}).collect()}fn 亸(&mut self,丳:&I,产:&丿,丠:&[乽])->O<亦>{let
mut 丰=丳.clone();if!侙(&mut 丰,产.丆())||self.倅(&丰){return None;}self.亷+=1;let 乗=self.佗(&丰,丠,&[],false);let mut 丆=产.丆().to_vec();丆.extend_from_slice(&乗.丆);Some(亦{丆,両:乗.両,first:Some(亟(产.丆())),不:None,})}fn
估(&self,丌:&亦,丠:&[乽])->C{let 业=self.佴(&丌.両,丠,C::MIN);match&丌.不{Some(不)if!不.is_empty()=>业.min(self.佴(&丌.両,不,C::MIN)),_=>业,}}}impl 份{fn 儖(&mut self,丣:&[亦],乏:&[O<C>],丠:&[乽],(乶,争):(O<F>,F),丏:乘,么:&mut
亄,)->O<F>{let 乶=乶?;let 兲=|丈:F|乏[丈].unwrap_or(C::MIN);let mut 乌:K<F> =(0..丣.len()).collect();乌.sort_by_key(|&丈|伝(兲(丈)));let mut 于:K<F> =乌.into_iter().take(争).collect();if!于.contains(&乶){于.push(乶);}let
mut 亪:K<K<I>> =K::new();for&丈 in&于{let 丌=&丣[丈];let mut 偤=K::new();if 丌.両.丝().is_none(){let mut 丯:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for 乍 in
丠.iter().chain(不){if!丯.contains(&乍.丆.as_slice()){丯.push(&乍.丆);偤.push(侕(&丌.両,&乍.丆));}}}亪.push(偤);}let 乮:F=亪.iter().map(K::len).sum();self.伄=(于.len(),乮);let
mut 严=乮;let mut 丑:O<(C,M,F)> =None;for(乭,&丈)in 于.iter().enumerate(){let mut 乔=if 亪[乭].is_empty(){self.估(&丣[丈],丠)}else{C::MAX};for 仱 in&亪[乭]{let 下=self.允(仱,丏,严,么);严-=1;乔=乔.min(下);}let
亟=(乔,丈==乶,伝(乭));let 供=丑.is_none_or(|(d,t,r)|亟>(d,t,伝(r)));if 供{丑=Some((乔,丈==乶,乭));}}丑.map(|(_,_,乭)|于[乭])}fn 允(&self,j:&I,丏:乘,严:F,么:&mut 亄,)->C{if j.丝().is_some(){return
self.下(j);}let 乵=严.max(1);let 伎=match 丏.乔{Some(乔)=>{let 乬=乞::now();let 件=乔.saturating_duration_since(乬).div_f64(乵 as 乸);乘{乜:Some(乬+件.mul_f64(0.6)),丸:Some(乬+件),乔:None,亐:Q::MAX,}}None=>乘{乜:None,丸:None,乔:None,亐:(丏.亐/乵
as Q).max(1),},};let 丩=俉(j,伎,么,None,(None,None));丩.业.unwrap_or_else(||self.下(j))}}fn 兓(乏:&[O<C>],便:&[M],(乻,丈):(C,F),丮:C,mut 佪:impl FnMut(F)->C,)->O<F>{let
mut 伂=(佪(丈),丈);for(丛,业)in 乏.iter().enumerate(){let 佘=业.is_some_and(|业|业>=乻.saturating_sub(丮));if 丛==丈||!佘||!便[丛]{continue;}let 下=佪(丛);if 下>伂.0{伂=(下,丛);}}(伂.1!=丈).then_some(伂.1)}fn
元(丏:乘,乵:Z)->乘{let 乬=乞::now();let 佱=乸::from(乵)/100.0;let 中=|t:乞|乬+t.saturating_duration_since(乬).mul_f64(佱);乘{乜:丏.乜.map(中),丸:丏.丸.map(中),乔:None,亐:(伜::from(丏.亐)*伜::from(乵)/100).max(1)as
Q,}}impl 份{fn 兔(&self,丣:&[亦],乏:&[O<C>],丠:&[乽],(乻,丈):(C,F),(丮,仪):(C,F),)->O<F>{let l=self;let 佪=|丌:&亦|{if 丌.両.丝()==Some(也::亍(l.丂)){return 仁;}let 仄=l.仄(&丌.両);let
不=丌.不.as_deref().unwrap_or(&[]);let mut 仨:K<C> =丠.iter().chain(不).map(|乍|l.下(&侕(&丌.両,&乍.丆))).collect();if 仨.is_empty(){return l.下(&丌.両).saturating_add(仄);}仨.sort_unstable();仨.truncate(仪.max(1));let
众:C=仨.iter().fold(0i64,|a,&v|a.saturating_add(v));(众/仨.len()as C).saturating_add(仄)};let 便:K<M> =丣.iter().map(|丌|丌.不.is_some()).collect();兓(乏,&便,(乻,丈),丮,|i|佪(&丣[i]))}fn
兄(&self,丣:&[亦],乏:&[O<C>],丠:&[乽],(乶,乫):(O<F>,佊),(亹,么):(乘,&mut 亄),)->O<F>{let 乶=乶?;let 伐=Duration::from_secs_f64(傳/1e6*侀().min(100.0),);let 亹=乘{丸:亹.丸.map(|丸|丸.checked_sub(伐).unwrap_or(丸)),..亹};let
亏=if 乫.仱==二::但{二::但}else{二::仿};let mut 乌:K<F> =(0..丣.len()).filter(|&丈|丈!=乶&&乏[丈].is_some()).collect();乌.sort_by_key(|&丈|伝(乏[丈]));let 于:K<F> =std::iter::once(乶).chain(乌).take(乫.于.max(1)).collect();let
mut 亪:K<K<I>> =K::new();for&丈 in&于{let 丌=&丣[丈];let mut 亽:K<(C,I)> =K::new();if 丌.両.丝().is_none(){let mut 丯:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for
乍 in 丠.iter().chain(不){if!丯.contains(&乍.丆.as_slice()){丯.push(&乍.丆);let 丰=侕(&丌.両,&乍.丆);亽.push((self.下(&丰),丰));}}}亽.sort_by_key(|(伫,_)|*伫);亽.truncate(乫.仡.max(1));亪.push(亽.into_iter().map(|(_,丰)|丰).collect());}let
乮:F=亪.iter().map(K::len).sum();let 冘=if 乫.乀{伜::from(亹.亐)*傕/100}else{伜::from(亹.亐)*伜::from(100-乫.乵.min(100))/100};let 克=Duration::from_secs_f64(僁/1e6*侀().min(100.0),);let
儜=(冘/乮.max(1)as 伜).max(1)as Q;let mut 严=乮;let mut 丑:O<(C,M,F)> =None;for(乭,&丈)in 于.iter().enumerate(){let mut 乔=if 亪[乭].is_empty(){self.估(&丣[丈],丠)}else{C::MAX};let
倦=|严:F|match 亹.丸{Some(丸)if 乫.乀=>{丸.saturating_duration_since(乞::now()).div_f64(严.max(1)as 乸)>=克}_=>true,};let mut 亏=亏;let mut 倎=true;if 乫.乀&&亏==二::仿&&!亪[乭].is_empty()&&!倦(严){if
乫.仱==二::信{亏=二::但;}else if 乭==0{return None;}else{严-=亪[乭].len();continue;}}for 仱 in&亪[乭]{if 亹.丸.is_some_and(|丸|乞::now()>=丸){return 丑.map(|(_,_,乭)|于[乭]);}if
亏==二::仿&&!倦(严){倎=false;严-=1;continue;}let mut 伎=乘{乜:None,丸:None,乔:None,亐:儜,};if let Some(丸)=亹.丸{let 乬=乞::now();let 件=丸.saturating_duration_since(乬).div_f64(严.max(1)as
乸);let 乜=if 亏==二::仿{0.6}else{0.9};伎.乜=Some(乬+件.mul_f64(乜));伎.丸=Some(乬+件);伎.亐=Q::MAX;}let 下=self.兂(仱,亏,伎,么);严-=1;乔=乔.min(下);}if!倎{if 乭==0{return None;}continue;}let
亟=(乔,丈==乶,伝(乭));let 供=丑.is_none_or(|(d,t,r)|亟>(d,t,伝(r)));if 供{丑=Some((乔,丈==乶,乭));}}丑.map(|(_,_,乭)|于[乭])}fn 兂(&self,j:&I,亏:二,丏:乘,么:&mut 亄)->C{if j.丝().is_some(){return
self.下(j);}match 亏{二::仿=>{let 丩=俉(j,丏,么,None,(None,None));丩.业.unwrap_or_else(||self.下(j))}二::但|二::信=>{if 仛(j).is_some(){return 仁;}let mut 丼=份{丂:self.丂,义:false,丏,亷:0,伉:仺::default(),仢:None,佺:偨(j),乖:None,伄:(0,0),亱:K::new(),};let
丌=丼.佗(j,&[],&[],true);丼.佴(&丌.両,&[],C::MIN)}}}}fn 倵(丣:&[亦],両:&I)->O<K<乽>>{丣.iter().find(|p|p.不.is_some()&&p.両.共(両)).and_then(|p|p.不.clone())}fn 兪(串:&[乽],丠:&mut
Vec<乽>)->M{let 乄:K<_> =丠.iter().map(|r|r.丆.clone()).collect();for 乍 in 串{if 丠.iter().any(|r|r.丆==乍.丆){continue;}丠.push(乍.clone());}丠.sort_by_key(|乍|乍.伫);丠.truncate(傼);丠.iter().map(|r|&r.丆).ne(&乄)}fn
俈(j:&I,丏:乘,么:&mut 亄)->位{偭(j,丏,么,None)}fn 偭(j:&I,丏:乘,么:&mut 亄,乖:O<伞>,)->位{let 偵=儺(j.乁());let 亇=(傏!=0&&倣(j.乁())&&仛(j).is_none()).then(||冀(j)).filter(|(_,丨)|!丨.is_empty());let
乑=亇.as_ref().map_or(j,|(丰,_)|丰);let 偙=(僝!=0&&倣(j.乁())&&仛(乑).is_none()).then(||兴(乑)).filter(|(_,丅)|!丅.is_empty());let 乑=偙.as_ref().map_or(乑,|(丰,_)|丰);let
倳=(偵&&傩!=0&&仛(乑).is_none()).then(||儻(乑)).filter(|(_,丨)|!丨.is_empty());let 体=倳.as_ref().map_or(乑,|(丰,_)|丰);let mut 丩=俉(体,丏,么,乖,(俜,傲));if let Some((_,丨))=倳{丩.丆.splice(0..0,丨);}if
let Some((_,丅))=偙{丩.丆.splice(0..0,丅);}if let Some((_,丨))=亇{丩.丆.splice(0..0,丨);}if 偵&&false{丩.丆=冓(j,&丩.丆);}丩}fn 俉(j:&I,丏:乘,么:&mut 亄,乖:O<伞>,(乔,乫):(O<F>,O<佊>),)->位{let
丂=j.丟();let mut 丩=位::default();if j.丝().is_some(){return 丩;}if let Some(丆)=仛(j){丩.丆=丆;丩.业=Some(仁);return 丩;}let 丱=|乵:乸|match(丏.乜,丏.丸){(Some(乜),Some(丸))=>Some(乜+(丸-乜).mul_f64(乵)),_=>None,};if
傞.is_some_and(|与|j.乁()>=与){么.両();}if 么.兤(j){let 丆=么.与(j,丱(0.4));let 儆=丆.iter().any(|丘|{matches!(丘,L::亓{..}|L::亴{..}|L::亙{..})});let 仉=傜&&!儆&&j.乁()>=傝&&j.三(丂)>=傛;if!仉{丩.么=true;丩.丆=丆;return
丩;}么.両();}let 亹=丏;let 丏=乫.filter(|乫|!乫.乀).map_or(丏,|乫|元(丏,乫.乵));let 丱=|乵:乸|match(丏.乜,丏.丸){(Some(乜),Some(丸))=>Some(乜+(丸-乜).mul_f64(乵)),_=>None,};let mut
丼=份{丂,义:false,丏:乘{乜:丱(傄),..丏},亷:0,伉:仺::default(),仢:None,佺:偨(j),乖,伄:(0,0),亱:{亱(j,丂)},};let mut 丠=K::new();let mut 丣:K<亦> =K::new();let mut 伥=K::new();let
mut 佟=false;let mut 亸:K<丿> =K::new();let mut 乑=丼.乖.as_ref().filter(|g|g.乑).map(|g|丿::仔(g.丌.clone()));while 丩.侠<債&&(丣.is_empty()||!丼.亇()){let 俄=match 乑.take(){Some(产)=>丼.亸(j,&产,&丠),None=>None,};let
丌=if let Some(丌)=俄{丌}else if 佟{let Some(产)=亸.pop()else{break;};match 丼.亸(j,&产,&丠){Some(丌)=>丌,None=>continue,}}else{丼.佗(j,&丠,&伥,true)};丩.侠+=1;let 偗=丣.iter().any(|p|p.丆==丌.丆);let
first=丌.first;let 健=丼.亇();let mut 丌=丌;let mut 倾=false;if!健&&!偗{let 串=倵(&丣,&丌.両).unwrap_or_else(||丼.俿(&丌.両));倾=兪(&串,&mut 丠);丌.不=Some(串);}if!偗{丣.push(丌);}if
健{break;}if!倾&&!佟{match first{Some(first)=>伥.push(first),None=>{佟=true;亸=丼.仢.clone().unwrap_or_default();亸.retain(|a|!伥.contains(&亟(a.丆())));let 佹=丼.佹(j,j);let
亞=|a:&丿|{丼.伉.get(&亟(a.丆())).copied().unwrap_or(C::MIN)};let mut 侼=false;if!侼{亸.sort_by_key(亞);}}}}}let 儝=!丼.亇();丩.亸=F::from(佟);丩.亷=丼.亷;丩.丠=丠.len();丩.丣=丣.len();let
侮=||丏.丸.is_some_and(|t|乞::now()>=t);let mut 乏:K<O<C>> =vec![None;丣.len()];for 丈 in(0..丣.len()).rev(){if 丈+1<丣.len()&&侮(){break;}乏[丈]=Some(丼.估(&丣[丈],&丠));}let
仳=|乏:&[O<C>]|{let mut 丑:O<(C,F)> =None;for(丈,业)in 乏.iter().enumerate().rev(){if let Some(业)=*业{if 丑.is_none_or(|(乻,_)|业>乻){丑=Some((业,丈));}}}丑};let mut
丑=仳(&乏);丼.丏.乜=丏.丸;while let Some((_,丈))=丑{if 丣[丈].不.is_some()||侮(){break;}let 串=倵(&丣,&丣[丈].両).unwrap_or_else(||丼.俿(&丣[丈].両));丣[丈].不=Some(串);丩.倍+=1;乏[丈]=Some(丼.估(&丣[丈],&丠));丑=仳(&乏);}if
let(Some((丮,仪)),Some((乻,丈)))=(僃,丑){if!侮(){if let Some(丛)=丼.兔(&丣,&乏,&丠,(乻,丈),(丮,仪)){丑=Some((乏[丛].unwrap_or(C::MIN),丛));}}}if let Some(乫)=乫.filter(|乫|!乫.乀||儝){let
乶=丑.map(|(_,丈)|丈);let 伂=丼.兄(&丣,&乏,&丠,(乶,乫),(亹,么));if let Some(丈)=伂{丑=Some((乏[丈].unwrap_or(C::MIN),丈));}}else if let Some(争)=乔{let 俄=乞::now();for(丈,业)in
乏.iter_mut().enumerate(){业.get_or_insert_with(||丼.估(&丣[丈],&丠));}丑=仳(&乏);let 乶=丑.map(|(_,丈)|丈);let 侢=丼.儖(&丣,&乏,&丠,(乶,争),丏,么);if let Some(丈)=侢{丑=Some((乏[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乁(),丼.伄.0,丼.伄.1,J::from(侢.is_some()&&侢!=乶),俄.elapsed
().as_secs_f64()*1000.0);}丩.业=丑.map(|(业,_)|业);if let Some((_,丈))=丑{丩.偧=丼.乖.as_ref().is_some_and(|g|!g.丌.is_empty()&&丣[丈].丆.starts_with(&g.丌));丩.伺=丼.乖.as_ref().map_or(0,|g|{g.伺.iter().filter(|p|p.iter().all(|c|丣[丈].丆.contains(c))).count()});let
mut 乚=j.clone();for&丘 in&丣[丈].丆{if 乚.乒(丘){丩.丆.push(丘);}}}丩}fn 兣(丏:&dyn Fn(乞,Z)->乘,mut 么:亄,侭:impl BufRead,佰:impl Write,)->Result<(),乧>{let mut 兯=俭::default();乯(侭,佰,|伋,亣,与,乑|match
I::read(伋,亣,亚::侅,与){Ok(j)=>{let 亀=乖(&j,&mut 兯);let 丩=match 亀{Some(乖)=>{偭(&j,丏(乑,与),&mut 么,Some(乖))}None=>俈(&j,丏(乑,与),&mut 么),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",与,丩.侠,丩.亷,丩.丠,丩.倍,丩.亸,J::from(丩.偧),丩.伺,乑.elapsed());僸(&丩.丆)}Err(仰)=>{eprintln!("plan: cannot read the input: {}"
,仰);"WAIT".to_string()}},)}#[derive(Default)]struct 俭{冰:BTreeMap<Z,F>,}struct 伞{丌:K<L>,兗:M,乑:M,伺:K<K<L>>,兖:K<(F,C,C)>,偎:C,}impl 伞{fn 佾(&self,j:&I,q:F)->C{if
self.偎==0{return 0;}let(举,世)=(j.丁(q),j.丁(1-q));let mut 乮=0;for&(一,下,伶)in&self.兖{乮+=if 举.test(一){下}else if 世.test(一){-下}else{伶};}self.偎*乮/4}}fn 乖(j:&I,丠:&mut
俭)->O<伞>{let 乬=j.乁();{return None;}}const 傫:F=8;enum 傂{冭,}struct 僰{q:F,d:[J;T],乴:G,伈:G,乾:傂,冯:M,三:C,}const 傀:乸=45.0;const 傔:乸=800.0;const 俵:乸=1.0;const
僜:乸=0.7;fn 丏(乑:乞,与:Z)->乘{if let Some(亐)=冫("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乘{乜:None,丸:None,乔:None,亐,};}let
俈=if 与==1{俵.min(10.0)}else{俵};let 伖=(侀()*俈).min(100.0);let 兑=if 与==1{傔}else{傀};let 丬=Duration::from_secs_f64(兑/1000.0*伖);let 乔=俜.map(|_|{let 伖=侀().min(100.0);乑+Duration::from_secs_f64(傊/1000.0*伖)});乘{乜:Some(乑+丬.mul_f64(僜)),丸:Some(乑+丬),乔,亐:Q::MAX,}}const
僋:F=8;const 僅:仕=仕{且:2,丢:0,三:1,中:1,乴:2,伿:2,丹:4,仸:1,乩:0,侚:false,乌:僌,};const 僑:Z=0;const 僌:互=互::侉{仂:6};const 僊:J=J::MAX;const 僇:C=1;const 僬:们=们::俖;const 僈:C=16;const
僆:C=0;const 僉:F=32;fn 么()->亄{兜(僉)}fn 兜(争:F)->亄{let 亰=他::仾{乯:僋,争,乂:僅,併:僑,};let 为=僙.iter().map(|&乡|临{佶:僊,仅:僇,佢:僈,佐:僆,..乡}).collect();亄::主(亰,为,临::低).冩(僬)}fn
main(){let 冂=io::stdin();let 冃=io::stdout();if let Err(仰)=兣(&丏,么(),冂.lock(),冃.lock()){eprintln!("plan: {}",仰);std::process::exit(1);}}const 僭:&str="CG_TIME_SCALE";fn
侀()->乸{兟(冫(僭).ok().as_deref())}fn 兟(下:O<&str>)->乸{下.and_then(|亣|亣.trim().parse::<乸>().ok()).filter(|伖|伖.is_finite()&&*伖>0.0).unwrap_or(1.0)}const _:()=assert!(傓==16);const
傓:F=16;const 傃:乸=0.4;const 傽:J=4;#[derive(Clone,Copy)]struct 伣{乩:G,倌:G,伳:G,}impl 伣{fn 仟(j:&I)->伣{let(a,伪)=偈(j,U[0]);let(b,作)=偈(j,U[1]);let 乮=a[U[1]];let
侰=伪[U[1]];let mut 书=伣{乩:G::P,倌:G::P,伳:G::P,};for 一 in j.map().丗.iter(){if 伪[一]==J::MAX||作[一]==J::MAX{continue;}if 伪[一].abs_diff(作[一])<=1{书.倌.丧(一);}if 伪[一].abs_diff(作[一])<=傽{书.伳.丧(一);}let
兘=佂::from(伪[一])+佂::from(作[一])==佂::from(侰);if 乮>0.0&&兘&&一!=U[0]&&一!=U[1]&&a[一]*b[一]/乮>=傃{书.乩.丧(一);}}书}fn 佫(&self)->G{self.乩&self.伳}}fn 内(j:&I,兾:G)->[J;T]{let
丗=j.map().丗;let mut 万=[J::MAX;T];let mut 亢=兾&丗;let mut 亀=亢;let mut 东=0u8;while!亀.is_empty(){for 一 in 亀.iter(){万[一]=东;}let 丄=(亀.专()&丗).丐(亢);亢|=丄;亀=丄;东=东.saturating_add(1);}万}fn
偈(j:&I,丒:F)->([乸;T],[J;T]){let 乙=内(j,G::一(丒));let mut 乌:K<F> =j.map().丗.iter().filter(|&c|乙[c]!=J::MAX).collect();乌.sort_by_key(|&c|乙[c]);let mut 丵=[0.0;T];丵[丒]=1.0;for
一 in 乌{if 一==丒{continue;}let 乃=G::一(一).专()&j.map().丗;丵[一]=乃.iter().filter(|&n|乙[n]!=J::MAX&&乙[n]+1==乙[一]).map(|n|丵[n]).sum();}(丵,乙)}const Y:F=12;const
T:F=Y*Y;const 事:F=4*Y;const 亶:Q=(1<<事)-1;const 佄:Q=1|1<<12|1<<24|1<<36;const 來:Q=佄<<11;const 俲:Q=(1<<Y)-1;static 偻:[[Q;3];T]=僺();const fn 僺()->[[Q;3];T]{let
mut 偪=[[0u64;3];T];let mut 一=0;while 一<T{let(x,y)=(一%Y,一/Y);let mut 丄=[F::MAX;4];if y>0{丄[0]=一-Y;}if y+1<Y{丄[1]=一+Y;}if x>0{丄[2]=一-1;}if x+1<Y{丄[3]=一+1;}let
mut i=0;while i<4{if 丄[i]!=F::MAX{偪[一][丄[i]/事]|=1<<(丄[i]%事);}i+=1;}一+=1;}偪}#[derive(Clone,Copy,Debug,PartialEq)]struct G([Q;3]);impl G{const P:G=G([0;3]);const
偺:G=G([亶;3]);#[inline]fn 一(一:F)->G{let mut 乲=G::P;乲.丧(一);乲}#[inline]fn 乃(一:F)->G{G(偻[一])}#[inline]fn test(self,一:F)->M{(self.0[一/事]>>(一%事))&1!=0}#[inline]fn
丧(&mut self,一:F){self.0[一/事]|=1<<(一%事);}#[inline]fn clear(&mut self,一:F){self.0[一/事]&=!(1<<(一%事));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
亾(self)->[Q;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 丐(self,丛:G)->G{G([self.0[0]&!丛.0[0],self.0[1]&!丛.0[1],self.0[2]&!丛.0[2],])}#[inline]fn
iter(self)->侄{侄{侳:self.0,丱:0,}}#[inline]fn 佸(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俲)<<(事-Y)),(b>>Y)|((c&俲)<<(事-Y)),c>>Y,])}#[inline]fn 佷(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亶,((b<<Y)&亶)|(a>>(事-Y)),((c<<Y)&亶)|(b>>(事-Y)),])}#[inline]fn
偛(self)->G{let[a,b,c]=self.0;G([(a>>1)&!來&亶,(b>>1)&!來&亶,(c>>1)&!來&亶,])}#[inline]fn 停(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佄&亶,(b<<1)&!佄&亶,(c<<1)&!佄&亶,])}#[inline]fn
专(self)->G{let l=self;l.佸()|l.佷()|l.偛()|l.停()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丛:G)->G{G([self.0[0]&丛.0[0],self.0[1]&丛.0[1],self.0[2]&丛.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丛:G)->G{G([self.0[0]|丛.0[0],self.0[1]|丛.0[1],self.0[2]|丛.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丛:G){*self=*self|丛;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::偺.丐(self)}}struct 侄{侳:[Q;3],丱:F,}impl Iterator for 侄{type Item=F;#[inline]fn
next(&mut self)->O<F>{let l=self;while l.丱<3{let 佨=l.侳[l.丱];if 佨!=0{l.侳[l.丱]=佨&(佨-1);return Some(l.丱*事+佨.trailing_zeros()as F);}l.丱+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{亥{两:Z,x:J,y:J},亓{七:J,x:J,y:J},亴{x:J,y:J},亙{x:J,y:J},}impl L{fn 冑(&self)->乧{match*self{L::亥{两,x,y}=>format!("MOVE {} {x} {y}",两),L::亓{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亴{x,y}=>format!("BUILD MINE {x} {y}"),L::亙{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
僸(丆:&[L])->乧{if 丆.is_empty(){return "WAIT".to_string();}let mut 乆=乧::with_capacity(16*丆.len());for(丈,丘)in 丆.iter().enumerate(){if 丈>0{乆.push(';');}乆.push_str(&丘.冑());}乆}#[derive(Clone,Copy,PartialEq,Default)]enum
亚{住,冮,僶,#[default]侅,}impl 亚{fn 京(self)->J{match self{亚::住=>1,_=>3,}}fn 佑(self)->M{matches!(self,亚::僶|亚::侅)}fn 伤(self)->M{self==亚::侅}}const 些:J=J::MAX;struct
什{乷:G,丗:G,个:G,乕:Box<[J]>,专:[[[J;4];T];2],}thread_local!{static 傱:RefCell<O<Arc<什>>> =const{RefCell::new(None)};}impl 什{fn 兹(乷:G,个:G)->Arc<什>{傱.with(|今|{let
mut 今=今.borrow_mut();if let Some(伏)=今.as_ref(){if 伏.乷==乷&&伏.个==个{return Arc::clone(伏);}}let 伏=Arc::new(什::何(乷,个));*今=Some(Arc::clone(&伏));伏})}fn 何(乷:G,个:G)->什{let
丗=!乷;const 僞:[[(亿,亿);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 专=[[[些;4];T];2];for(q,丞)in 僞.iter().enumerate(){for 一 in
丗.iter(){let(x,y)=((一%Y)as 亿,(一/Y)as 亿);let mut 丵=0;for&(侣,侤)in 丞{let(伷,伸)=(x+侣,y+侤);if(0..Y as 亿).contains(&伷)&&(0..Y as 亿).contains(&伸){let 丄=伸 as F*Y+伷
as F;if 丗.test(丄){专[q][一][丵]=丄 as J;丵+=1;}}}}}let mut 乕=vec![些;T*T].into_boxed_slice();let mut 侻=[0u8;T];for 丒 in 丗.iter(){let 代=&mut 乕[丒*T..(丒+1)*T];代[丒]=0;侻[0]=丒
as J;let(mut 侪,mut 俆)=(0,1);while 侪<俆{let 一=侻[侪]as F;侪+=1;for&丄 in&专[0][一]{if 丄!=些&&代[丄 as F]==些{代[丄 as F]=代[一]+1;侻[俆]=丄;俆+=1;}}}}什{乷,丗,个,乕,专,}}#[inline]fn
乕(&self,丒:F,九:F)->J{self.乕[丒*T+九]}}const 傻:Z=100;const 亳:C=15;const 僲:[C;3]=[1,4,20];const U:[F;2]=[0,T-1];#[derive(Clone,Copy,PartialEq)]enum 也{亍(F),佇,}enum
亊{侐,侏(F),佋(F),}#[derive(Clone)]struct I{map:Arc<什>,丷:亚,不:[G;2],丁:[G;2],举:G,乤:G,丅:[G;2],七:[G;3],亭:G,仧:[Z;T],三:[C;2],丢:[C;2],丟:F,乁:Z,仞:Z,丝:O<也>,仝:M,伲:[M;2],}impl
I{fn 共(&self,丛:&I)->M{let l=self;Arc::ptr_eq(&l.map,&丛.map)&&l.丷==丛.丷&&l.不==丛.不&&l.丁==丛.丁&&l.举==丛.举&&l.乤==丛.乤&&l.丅==丛.丅&&l.七==丛.七&&l.亭==丛.亭&&l.仧==丛.仧&&l.三==丛.三&&l.丢==丛.丢&&l.丟==丛.丟&&l.乁==丛.乁&&l.仞==丛.仞&&l.丝==丛.丝}}fn
儱(mut 丫:G,不:G)->G{loop{let 丄=(丫|丫.专())&不;if 丄==丫{return 丫;}丫=丄;}}fn 儽(兀:G,一:F)->M{const 僖:[(亿,亿);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
仍=Y as 亿;let(x,y)=((一%Y)as 亿,(一/Y)as 亿);let mut 伱=[false;8];for(侹,&(侣,侤))in 伱.iter_mut().zip(僖.iter()){let(伷,伸)=(x+侣,y+侤);*侹=(0..仍).contains(&伷)&&(0..仍).contains(&伸)&&兀.test((伸*仍+伷)as
F);}let Some(乑)=伱.iter().position(|&侹|!侹)else{return true;};let mut 偔=0;let mut 乛=false;let mut 佤=false;for 东 in 1..=8{let 丱=(乑+东)%8;if 伱[丱]{if!佤{佤=true;乛=false;}乛|=丱%2==0;}else
if 佤{佤=false;偔+=F::from(乛);}}偔<=1}fn 倫(丫:G,不:G,一:F)->G{let 乃=G::乃(一);if!(乃&丫).is_empty()&&(乃&不).丐(丫).is_empty(){丫|G::一(一)}else{儱(丫,不)}}fn 亝(不:G,伊:F)->G{if!不.test(伊){return
G::P;}let mut 丫=G::一(伊);loop{let 丄=(丫|丫.专())&不;if 丄==丫{return 丫;}丫=丄;}}impl I{fn 丟(&self)->F{self.丟}fn 乁(&self)->Z{self.乁}fn 丝(&self)->O<也>{self.丝}fn 丷(&self)->亚{self.丷}fn
休(&self,q:F)->C{let l=self;let 丅=l.丅[q];l.三[q]+10*C::from((丅&l.七[0]).count())+20*C::from((丅&l.七[1]).count())+30*C::from((丅&l.七[2]).count())}fn 三(&self,q:F)->C{self.三[q]}fn
丢(&self,q:F)->C{self.丢[q]}fn 俐(&self,q:F)->F{self.丅[q].count()as F}fn map(&self)->&什{&self.map}fn 丙(&self,q:F)->G{self.不[q]}fn 丁(&self,q:F)->G{self.丁[q]}fn
丅(&self,q:F)->G{self.丅[q]}fn 仦(&self,一:F)->O<(Z,J)>{let l=self;(l.丅[0]|l.丅[1]).test(一).then(||(l.仧[一],l.侱(一)))}fn 亡(&self)->G{self.丅[self.丟]&self.亭}fn
丨(&self)->G{self.举}fn 乥(&self)->G{self.乤}fn 冚(&self,一:F)->O<J>{(一<T&&(self.丅[0]|self.丅[1]).test(一)).then(||self.侱(一))}fn 仏(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
冁(&mut self,q:F){let l=self;let 冠=l.仝;if l.仝{debug_assert_eq!(l.丁,[亝(l.不[0],U[0]),亝(l.不[1],U[1])]);}else{l.丁=[亝(l.不[0],U[0]),亝(l.不[1],U[1])];l.仝=true;}let
儓=l.丅[q].丐(l.丁[q]);l.侾(儓);if!(冠&&l.伲==[true;2]){l.倐();}debug_assert_eq!(l.丢,[l.佥(0),l.佥(1)]);l.三[q]+=l.丢[q];if l.三[q]<0{l.三[q]=0;l.侾(l.丅[q]);l.伲[q]=false;}l.亭|=l.丅[q];}fn
倐(&mut self){for q in 0..2{self.倏(q);}}fn 倏(&mut self,q:F){self.丢[q]=self.佥(q);self.伲[q]=true;}fn 佥(&self,q:F)->C{let l=self;let 丁=l.丁[q];let 丅=丁&l.丅[q];let
mut 丢=C::from(丁.count())+4*C::from((丁&l.举).count());for(七,农)in 僲.iter().enumerate(){丢-=农*C::from((丅&l.七[七]).count());}丢}fn 佝(&mut self){let l=self;if l.丝.is_some(){return;}if
l.丟==1{if l.乁>=傻{l.丝=Some(match l.休(0).cmp(&l.休(1)){俒=>也::亍(0),俓=>也::亍(1),俑=>也::佇,});return;}l.乁+=1;}l.丟=1-l.丟;l.冁(l.丟);}fn 侺(&mut self,丆:&[L]){let l=self;if
l.丝.is_some(){return;}let 侦=l.仞;for&丘 in 丆{if l.儙(丘,侦){continue;}l.乒(丘);if l.丝.is_some(){return;}}l.佝();}fn 儙(&self,丘:L,侦:Z)->M{let l=self;match 丘{L::亥{两,x,y}=>{l.企(x,y).is_none()||两>=侦||l.倥(l.丟,两).is_none()}L::亓{七,x,y}=>{l.企(x,y).is_none()||七==0||七>l.丷.京()}L::亴{x,y}|L::亙{x,y}=>{l.企(x,y).is_none()}}
}#[inline]fn 企(&self,x:J,y:J)->O<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乷.test(y*Y+x)).then_some(y*Y+x)}fn 倥(&self,q:F,两:Z)->O<F>{self.丅[q].iter().find(|&一|self.仧[一]==两)}#[inline]fn
侱(&self,一:F)->J{if self.七[0].test(一){1}else if self.七[1].test(一){2}else{3}}fn 伦(&self,义:F)->G{let 乥=self.乤&self.不[义];let 丁=self.丁[义];乥|(丁&(丁&乥).专())}fn
亅(&self,q:F,七:J)->G{let l=self;debug_assert!((1..=3).contains(&七));let 义=1-q;let 丅=l.丅[0]|l.丅[1];let 伮=l.仚();let 写=match 七{1 if l.丷==亚::住=>l.七[1]|l.七[2],1=>丅,2=>l.七[1]|l.七[2],_=>G::P,};let
亅=伮|l.不[义].丐(写);if 七<3{亅.丐(l.伦(义))}else{亅}}fn 佞(&self,q:F)->[G;3]{let l=self;let 义=1-q;let 丅=l.丅[0]|l.丅[1];let 伮=l.仚();let 世=l.不[义];let 从=l.七[1]|l.七[2];let
冡=if l.丷==亚::住{从}else{丅};let 伦=l.伦(义);let 仭=[(伮|世.丐(冡)).丐(伦),(伮|世.丐(从)).丐(伦),伮|世,];debug_assert!((1..=3u8).all(|七|仭[F::from(七)-1]==l.亅(q,七)));仭}fn 佖(&self,q:F,七:J,一:F)->M{let
l=self;let 义=1-q;let 倮=l.丅[0].test(一)||l.丅[1].test(一);let 倊=if l.不[义].test(一){let 从=l.七[1].test(一)||l.七[2].test(一);let 儀=match 七{1 if l.丷==亚::住=>!从,1=>!倮,2=>!从,_=>true,};儀&&(七>=3||!l.億(义,一))}else{l.map.丗.test(一)&&!倮&&!l.举.test(一)&&!l.乤.test(一)&&一!=U[0]&&一!=U[1]};debug_assert_eq!(倊,l.亅(q,七).test(一));
倊}fn 億(&self,义:F,一:F)->M{let l=self;let 伈=|丱:F|l.乤.test(丱)&&l.丁[义].test(丱);l.乤.test(一)||(l.丁[义].test(一)&&l.map.专[0][一].iter().take_while(|&&丄|丄!=些).any(|&丄|伈(F::from(丄))))}fn
倿(&self,q:F,一:F)->M{let 丁=self.丁[q];丁.test(一)||!(G::乃(一)&丁).is_empty()}fn 伵(&self,q:F)->G{self.丁[q]|self.丁[q].专()}fn 仚(&self)->G{let l=self;let 丅=l.丅[0]|l.丅[1];let
儶=G::一(U[0])|G::一(U[1]);l.map.丗.丐(丅|l.举|l.乤|儶)}fn 乒(&mut self,丘:L)->M{let l=self;if l.丝.is_some(){return false;}let q=l.丟;let 仙=match 丘{L::亓{七,x,y}=>l.冔(q,七,x,y),L::亥{两,x,y}=>l.兏(q,两,x,y),L::亴{x,y}=>l.何(q,true,x,y),L::亙{x,y}=>l.何(q,false,x,y),};let
Some(仙)=仙 else{return false;};match 仙{亊::侐=>{}亊::侏(一)if l.仝=>{l.丁[q]=倫(l.丁[q],l.不[q],一);}亊::佋(一)if l.仝=>{l.丁[q]=倫(l.丁[q],l.不[q],一);let 世=l.丁[1-q];l.丁[1-q]=if!世.test(一){世}else
if 一!=U[1-q]&&儽(世,一){世.丐(G::一(一))}else{亝(l.不[1-q],U[1-q])};}亊::侏(_)=>l.丁[q]=亝(l.不[q],U[q]),亊::佋(_)=>{l.丁=[亝(l.不[0],U[0]),亝(l.不[1],U[1])];}}debug_assert!(!l.仝||l.丁==[亝(l.不[0],U[0]),亝(l.不[1],U[1])]);if
matches!(仙,亊::佋(_)){l.倐();}else{l.倏(q);}if!l.不[0].test(U[0]){l.丝=Some(也::亍(1));}else if!l.不[1].test(U[1]){l.丝=Some(也::亍(0));}true}fn 侾(&mut self,且:G){let
l=self;l.丅[0]=l.丅[0].丐(且);l.丅[1]=l.丅[1].丐(且);for 七 in&mut l.七{*七=七.丐(且);}l.亭=l.亭.丐(且);}fn 偫(&mut self,q:F,一:F)->亊{let l=self;if(l.丅[0]|l.丅[1]).test(一){l.侾(G::一(一));}debug_assert!(!l.亭.test(一));l.举.clear(一);l.乤.clear(一);let
义=1-q;if l.不[义].test(一){l.不[义].clear(一);l.不[q].丧(一);亊::佋(一)}else if l.不[q].test(一){亊::侐}else{l.不[q].丧(一);亊::侏(一)}}fn 冔(&mut self,q:F,七:J,x:J,y:J)->O<亊>{let
l=self;if 七==0||七>l.丷.京(){return None;}let 一=l.企(x,y)?;let 上=10*C::from(七);if l.三[q]<上||!l.倿(q,一)||!l.佖(q,七,一){return None;}let 仙=l.偫(q,一);l.偉(q,七,一,l.仞);l.仞=l.仞.saturating_add(1);l.三[q]-=上;Some(仙)}fn
偉(&mut self,q:F,七:J,一:F,两:Z){self.丅[q].丧(一);self.七[F::from(七)-1].丧(一);self.仧[一]=两;}fn 兏(&mut self,q:F,两:Z,x:J,y:J)->O<亊>{let l=self;let 丕=l.企(x,y)?;let
丒=l.倥(q,两)?;if!l.亭.test(丒){return None;}let 七=l.侱(丒);let 乃=l.map.专[q][丒];if 乃.contains(&(丕 as J))&&!l.佖(q,七,丕){return None;}let mut 丑=l.map.乕(丒,丕);let
mut 伬=None;for&丄 in 乃.iter().take_while(|&&丄|丄!=些){let 丄=F::from(丄);let 乕=l.map.乕(丄,丕);if 乕<丑&&l.佖(q,七,丄){丑=乕;伬=Some(丄);}}let 伬=伬?;let 仙=l.偫(q,伬);l.丅[q].clear(丒);l.七[F::from(七)-1].clear(丒);l.亭.clear(丒);l.偉(q,七,伬,两);Some(仙)}fn
何(&mut self,q:F,举:M,x:J,y:J)->O<亊>{let l=self;let 侗=if 举{l.丷.佑()}else{l.丷.伤()};let 一=l.企(x,y)?;let 兙=l.map.个.test(一);if!侗||l.三[q]<亳||兙!=举||!l.不[q].test(一)||!l.倿(q,一)||!l.仚().test(一){return
None;}if 举{l.举.丧(一);}else{l.乤.丧(一);}l.三[q]-=亳;Some(亊::侐)}}const 傷:C=1000000000;const 例:C=0;const 僀:C=1;const 僮:C=2;impl I{fn read(伋:&str,与:&str,丷:亚,乁:Z,)->Result<I,乧>{let
mut 个=K::new();let mut 之=伋.lines();let 丵=価(&mut 之,"mine spot count")?;for _ in 0..丵{let[x,y]=介(伒(&mut 之,"a mine spot")?,"a mine spot")?;个.push((佚(x)?,佚(y)?));}倠(之,"the initial input")?;let
mut 之=与.lines();let mut 侫=[0i64;4];for(下,买)in 侫.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侸]=介(伒(&mut 之,买)?,买)?;if 侸.abs()>傷{return
Err(format!("{}: {} is out of range",买,侸));}*下=侸;}let mut 乷=G::P;let mut 且=[G::P;2];let mut 丁=[G::P;2];for y in 0..Y{let 代=伒(&mut 之,"a map row")?.trim();if
代.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,代));}for(x,伽)in 代.bytes().enumerate(){let 一=y*Y+x;match 伽{b'#'=>乷.丧(一),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亃=F::from(伽==b'X'||伽==b'x');且[亃].丧(一);if 伽.is_ascii_uppercase(){丁[亃].丧(一);}}_=>{return Err(format!("map row {y} has {:?} at {x}",伽 as char))}}}}let 儅=価(&mut
之,"building count")?;let mut 五=K::new();for _ in 0..儅{let 介=介(伒(&mut 之,"a building")?,"a building")?;五.push(介);}let 俐=価(&mut 之,"unit count")?;let mut 丅=K::new();for
_ in 0..俐{let 介=介(伒(&mut 之,"a unit")?,"a unit")?;丅.push(介);}倠(之,"the turn's input")?;let 偄=五.iter().find(|倆|倆[0]==0&&倆[1]==例).ok_or("the bot's own HQ is not among the buildings")?;let
倱=侜(偄[2],偄[3],乷)?;let q=U.iter().position(|&伊|伊==倱).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倱))?;let mut 偞=G::P;for(x,y)in 个{if
乷.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}偞.丧(y*Y+x);}let 侓=|亃:F|if 亃==0{q}else{1-q};let mut j=I{map:什::兹(乷,偞),丷,不:[G::P;2],丁:[G::P;2],举:G::P,乤:G::P,丅:[G::P;2],七:[G::P;3],亭:G::P,仧:[0;T],三:[0;2],丢:[0;2],丟:q,乁,仞:1,丝:None,仝:false,伲:[false;2],};for
亃 in 0..2{let 亯=侓(亃);j.不[亯]=且[亃];j.丁[亯]=丁[亃];j.三[亯]=侫[2*亃];j.丢[亯]=侫[2*亃+1];}let mut 偁=G::P;for[亯,亏,x,y]in 五{let 亃=偐(亯)?;let 一=侜(x,y,乷)?;if!且[亃].test(一){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 偁.test(一){return Err(format!("two buildings at ({x}, {y})"));}偁.丧(一);match 亏{例 if
一==U[侓(亃)]=>{}例=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}僀=>j.举.丧(一),僮=>j.乤.丧(一),_=>return Err(format!("unknown building type {}",亏)),}}let
mut 丯=G::P;let mut 佧=0u32;for[亯,两,七,x,y]in 丅{let 亃=偐(亯)?;let 一=侜(x,y,乷)?;if!且[亃].test(一){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
丯.test(一){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 两=Z::try_from(两).map_err(|_|format!("unit id {} is out of range",两))?;if
丯.iter().any(|丛|j.仧[丛]==两){return Err(format!("two units have id {}",两));}丯.丧(一);j.丅[侓(亃)].丧(一);j.七[七 as F-1].丧(一);j.仧[一]=两;佧=佧.max(两);}if!丯.is_empty(){j.仞=佧.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佧))?;}j.亭=j.丅[q];j.仝=j.丁==[亝(j.不[0],U[0]),亝(j.不[1],U[1])];j.伲=[0,1].map(|q|j.
丢[q]==j.佥(q));Ok(j)}}fn 伒<'a>(之:&mut Lines<'a>,买:&str)->Result<&'a str,乧>{之.next().ok_or_else(||format!("the text ends before {}",买))}fn 倠(mut 之:Lines<'_>,买:&str)->Result<(),乧>{match
之.find(|乆|!乆.trim().is_empty()){Some(乆)=>Err(format!("extra text after the end of {}: {:?}",买,乆)),None=>Ok(()),}}fn 介<const N:F>(乆:&str,买:&str)->Result<[C;N],乧>{let
mut 亾=乆.split_whitespace();let mut 仨=[0i64;N];for 下 in&mut 仨{let 交=亾.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",买,乆))?;*下=交.parse().map_err(|_|format!("{}: {:?} is not an integer",买,交))?;}if
亾.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",买,乆));}Ok(仨)}fn 価(之:&mut Lines<'_>,买:&str)->Result<F,乧>{let[丵]=介(伒(之,买)?,买)?;F::try_from(丵).ok().filter(|&丵|丵<=T).ok_or_else(||format!("{}: {} is out of range",买,丵))}fn
佚(下:C)->Result<F,乧>{F::try_from(下).ok().filter(|&下|下<Y).ok_or_else(||format!("coordinate {} is off the map",下))}fn 侜(x:C,y:C,乷:G)->Result<F,乧>{let 一=佚(y)?*Y+佚(x)?;if
乷.test(一){return Err(format!("({x}, {y}) is a void cell"));}Ok(一)}fn 偐(亯:C)->Result<F,乧>{match 亯{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亯)),}}const
傡:C=15;const 僂:C=6;const 俶:C=10;const 僘:J=3;const 僧:M=false;const 傦:C=0;const fn 佣(q:F)->F{if q==0{1}else{T-2}}const fn 俎(亂:M,一:F)->F{if 亂{T-1-一}else{一}}fn
冎(亂:M,且:G)->K<F>{let mut 万:K<F> =且.iter().collect();if 亂{万.reverse();}万}#[derive(Clone,Copy)]struct 临{乎:C,余:C,倓:J,侬:C,佢:C,倻:C,佶:J,倒:C,們:C,佐:C,伇:C,优:C,乐:C,伌:C,以:C,仅:C,佼:M,佬:M,佣:C,}impl
临{const fn 亂(&self,q:F)->M{if q==1{self.佼}else{self.佬}}const 低:临=临{乎:3,余:2,倓:12,侬:4,佢:傡,倻:僂,佶:僘,倒:2,們:2,佐:0,伇:0,优:0,乐:0,伌:0,以:0,仅:0,佼:僧,佬:false,佣:傦,};const
fn 冨(self,伇:C,优:C,乐:C)->临{临{伇,优,乐,..self}}const fn 冧(self,伌:C,以:C)->临{临{伌,以,..self}}}fn 佁(一:F)->(J,J){((一%Y)as J,(一/Y)as J)}fn 乳(j:&I,丒:G)->[J;T]{let mut
乙=[J::MAX;T];let 丗=j.map().丗;let mut 习=丒&丗;let mut 丯=习;let mut d=0u8;while!习.is_empty(){for 一 in 习.iter(){乙[一]=d;}let 丄=(习.专()&丗).丐(丯);丯|=丄;习=丄;d=d.saturating_add(1);}乙}fn
優(j:&I)->J{let 乙=乳(j,j.丙(0));j.丙(1).iter().map(|一|乙[一]).min().unwrap_or(J::MAX)}struct 仗<'a>{乡:&'a 临,丂:F,世:[J;T],伙:[J;T],乀:G,乛:G,並:G,个:G,丅:G,}impl 仗<'_>{fn
主<'a>(j:&I,乡:&'a 临)->仗<'a>{let 丂=j.丟();let 举=乳(j,j.丙(丂));let 世=乳(j,j.丙(1-丂));let 伙=乳(j,G::一(U[1-丂]));let 乀=j.map().丗.丐(j.丙(0)|j.丙(1));let mut 乛=G::P;for
一 in 乀.iter(){if 举[一]<=世[一]{乛.丧(一);}}仗{乡,丂,世,伙,乀,乛,並:j.丙(丂),个:j.map().个,丅:j.丅(丂),}}fn 下(&self,一:F)->C{let l=self;let p=l.乡;let 乎=C::from((G::一(一).专()&l.乀).count());let
仂=p.倓;let 余=C::from(仂)-C::from(l.世[一].min(仂));let 伊=if p.侬>0{C::from(l.伙[一].min(30))/p.侬}else{0};let 不=C::from((G::一(一).专()&l.並).count());let 乆=if 不<=1{p.优}else{0};let
乐=if l.个.test(一){p.乐}else{0};let 乐=if 一==佣(l.丂)&&l.个.test(一){乐+p.佣}else{乐};let 佻=if 乎==0{p.伌}else{0};let 以=p.以*(22-C::from(l.伙[一].min(22)));let 仅=p.仅*C::from((G::一(一).专()&l.丅).count());p.乎*乎+p.余*余-伊+p.伇*不-乆+乐-佻+以-仅}fn
丑(&self,且:G)->O<F>{let 冉=self.乡.亂(self.丂);且.iter().max_by_key(|&一|(self.下(一),伝(俎(冉,一))))}fn 侟(&mut self,一:F){let l=self;l.乀.clear(一);l.乛.clear(一);l.並.丧(一);l.丅.丧(一);}}fn
伻(j:&mut I,丘:L,万:&mut Vec<L>)->M{let 俺=j.乒(丘);if 俺{万.push(丘);}俺}fn 东(j:&mut I,丒:F,九:F,万:&mut Vec<L>)->M{let Some((两,_))=j.仦(丒)else{return false;};let(x,y)=佁(九);伻(j,L::亥{两,x,y},万)}fn
军(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-俶}#[derive(Clone,Copy)]enum 乼{传,仓{丨:J,丅:J},}fn 俏(j:&I,乡:&临,付:乼)->K<L>{let mut 乚=j.clone();let
mut 与=仗::主(j,乡);let mut 万=K::new();亮(&mut 乚,&mut 与,&mut 万);match 付{乼::传=>兦(&mut 乚,&mut 与,&mut 万),乼::仓{丨,丅}=>{儤(&mut 乚,&mut 与,丨,丅,&mut 万)}}万}fn 亮(j:&mut
I,与:&mut 仗<'_>,万:&mut Vec<L>){let 丂=与.丂;let mut 仉:K<F> =K::new();loop{let 久=j.亅(丂,1);let mut 仳:O<(Z,F)> =None;for 丒 in 冎(与.乡.亂(丂),j.亡()){if 仉.contains(&丒){continue;}let
仌=(G::一(丒).专()&与.乀&久).count();if 仌==0{仉.push(丒);}else if 仳.is_none_or(|(n,_)|仌<n){仳=Some((仌,丒));}}let Some((_,丒))=仳 else{break;};与.丅.clear(丒);match 与.丑(G::一(丒).专()&与.乀&久){Some(九)if
东(j,丒,九,万)=>与.侟(九),_=>{与.丅.丧(丒);仉.push(丒);}}}for 丒 in 仉{if!j.亡().test(丒){continue;}let 丕=[与.乛,与.乀].into_iter().find_map(|且|{且.iter().min_by_key(|&一|{(j.map().乕(丒,一),俎(与.乡.亂(丂),一),)})});if
let Some(丕)=丕{东(j,丒,丕,万);}}}fn 兦(j:&mut I,与:&mut 仗<'_>,万:&mut Vec<L>){let 丂=与.丂;let p=与.乡;let h=(p.佢-C::from(j.乁())).max(p.倻);let 冏=(C::from(優(j))-p.倒).max(0)/p.們.max(1)+p.佐;loop{let
三=j.三(丂);let 丅=j.俐(丂)as C;let 件=C::from(与.乛.count());let 一=与.丑(j.伵(丂)&与.乀&j.亅(丂,1));let 偱=军(h,(件/(丅+1)).min(冏));let 個=一.is_some()&&三>=俶&&偱>0;let 值=4*h-亳;let
乐=倽(j,与);let 儊=乐.is_some()&&三>=亳&&值>0;if 儊&&(!個||值>=偱){let(x,y)=佁(乐.unwrap_or_default());if 伻(j,L::亴{x,y},万){continue;}break;}let Some(一)=一.filter(|_|個)else{break;};let(x,y)=佁(一);if!伻(j,L::亓{七:1,x,y},万){break;}与.侟(一);}}fn
倽(j:&I,与:&仗<'_>)->O<F>{let 丂=与.丂;(j.map().个&j.丁(丂)&j.仚()).iter().filter(|&乐|与.世[乐]>与.乡.佶).min_by_key(|&乐|{(j.map().乕(U[丂],乐),俎(与.乡.亂(丂),乐),)})}fn 儤(j:&mut
I,与:&mut 仗<'_>,丨:J,丅:J,万:&mut Vec<L>,){let 丂=与.丂;for _ in 0..丨{let Some(乐)=倽(j,与)else{break;};let(x,y)=佁(乐);if!伻(j,L::亴{x,y},万){break;}}for _ in 0..丅{let
Some(一)=与.丑(j.伵(丂)&与.乀&j.亅(丂,1))else{break;};let(x,y)=佁(一);if!伻(j,L::亓{七:1,x,y},万){break;}与.侟(一);}}fn 亢(j:&I)->M{if j.丝().is_some(){return false;}let 丂=j.丟();let
三=j.三(丂);let 丹=仼::主(j,丂,true);j.丙(1-丂).iter().any(|一|丹.上[一]<=三)}#[derive(Clone,Copy)]struct 乊{予:J,付:乼,}const 俔:J=J::MAX;const 傁:[乼;8]=[乼::传,乼::仓{丨:0,丅:0},乼::仓{丨:0,丅:1},乼::仓{丨:0,丅:2},乼::仓{丨:0,丅:俔,},乼::仓{丨:1,丅:0},乼::仓{丨:1,丅:1},乼::仓{丨:1,丅:俔,},];struct
俛<'a>{为:&'a[临],伴:临,乗:乊,仆:O<乞>,兵:伢,}impl 俛<'_>{fn 乡(&self,东:乊)->&临{&self.为[F::from(东.予)%self.为.len()]}fn 丆(&self,j:&I,东:乊)->K<L>{俏(j,self.乡(东),东.付)}}fn
俀(j:&I,丂:F)->Q{let mut hash:Q=0xcbf29ce484222325;let mut 侵=|交:Q|hash=(hash^交).wrapping_mul(0x0100000001b3);for(冊,乲)in[j.丙(丂),j.丅(丂),j.丨()].into_iter().enumerate(){for
一 in 乲.iter(){侵(((冊 as Q)<<8)|一 as Q);}侵(0xff);}侵(j.三(丂)as Q);hash}enum 他{仾{乯:F,争:F,乂:仕,併:Z,},}enum 们{修,俖,}struct 亄{亰:他,为:K<临>,伴:临,丌:K<乊>,你:K<Q>,伕:F,丣:Z,伾:们,伔:M,}impl
亄{fn 主(亰:他,为:K<临>,伴:临)->亄{亄{亰,为,伴,丌:K::new(),你:K::new(),伕:0,丣:0,伾:们::修,伔:false,}}fn 冩(mut self,伾:们)->亄{self.伾=伾;self}fn 兤(&mut self,j:&I)->M{let l=self;let
兼=matches!(l.亰,他::仾{..});let 入=!兼&&l.丣>0&&l.伕>=l.你.len();if!l.伔&&(入||亢(j)){l.伔=true;}!l.伔}fn 両(&mut self){self.伔=true;}fn 与(&mut self,j:&I,仆:O<乞>)->K<L>{let
l=self;if l.丣==0&&matches!(l.亰,他::仾{..}){let 丂=j.丟();let 價=match l.伾{们::修=>false,们::俖=>丂==1,};if 價{let 亂=免(j,丂);for 乡 in l.为.iter_mut(){if 丂==1{乡.佼=亂;}else{乡.佬=亂;}}}}let
候=俛{为:&l.为,伴:l.伴,乗:乊{予:0,付:乼::传,},仆,兵:伢::傋,};let 丂=j.丟();let 党=l.你.get(l.伕)==Some(&俀(j,丂));let 儣=matches!(l.亰,他::仾{併,..}if 併>0&&j.乁()>=併);if!党||儣{let first=l.丣==0;l.丌=match
l.亰{他::仾{乯,争,乂,..}=>{let 乂=&乂;let 乗=僕;let mut 丞=丌(j,&l.为,乗,乯,争,仆,乂,);丞.resize(乯,乗);丞}};l.你=match l.亰{他::仾{..}=>兽(j,&l.为,&l.丌),};l.伕=0;l.丣+=1;}let 东=l.丌.get(l.伕).copied().unwrap_or(候.乗);l.伕+=1;候.丆(j,东)}}fn
兽(j:&I,为:&[临],丌:&[乊])->K<Q>{let 丂=j.丟();let mut 倴=K::with_capacity(丌.len());let mut 亲=j.clone();for&东 in 丌{if 亲.丝().is_some(){break;}倴.push(俀(&亲,丂));亲=侔(&亲,&丆(&亲,为,东));}倴}const
僯:C=3;struct 伢{乯:C,}impl 伢{const 傋:伢=伢{乯:僯};}fn 丞(j:&I,丒:G)->[J;T]{let 丗=j.map().丗;let mut 乙=[J::MAX;T];let mut 习=丒&丗;let mut 丯=习;let mut d=0u8;while!习.is_empty(){for
一 in 习.iter(){乙[一]=d;}let 丄=(习.专()&丗).丐(丯);丯|=丄;习=丄;d=d.saturating_add(1);}乙}fn 冟(j:&I,q:F)->C{let 並=丞(j,j.丁(q));let 世=丞(j,j.丁(1-q));j.map().丗.iter().map(|一|match
並[一].cmp(&世[一]){_ if 並[一]==J::MAX=>0,俓=>2,俑=>1,俒=>0,}).sum()}const 僙:[临;27]=为();const 僕:乊=乊{予:16,付:乼::传,};const fn 为()->[临;27]{let 伇=[0,2,4];let 优=[0,3,6];let
以=[0,1,2];let mut 万=[临::低;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 伌=if g>0||t>0{4}else{0};万[i]=临::低.冨(伇[g],优[t],0).冧(伌,以[w]);i+=1;}万}#[derive(Default)]struct
侑{且:C,丢:C,三:C,乴:C,中:C,伿:C,丹:C,仸:C,}#[derive(Clone,Copy)]struct 仕{且:C,丢:C,三:C,中:C,乴:C,伿:C,丹:C,仸:C,乩:C,侚:M,乌:互,}#[derive(Clone,Copy,PartialEq)]enum 互{俨,俚(侈),侉{仂:C},仫(仫),俕,}fn
冐(j:&I,q:F)->[J;T]{let 並=乳(j,G::一(U[q]));let 世=乳(j,G::一(U[1-q]));let mut 亩=G::P;let mut 乛=G::P;for c in j.map().丗.iter(){if 並[c]==J::MAX||世[c]==J::MAX{continue;}if
並[c]==世[c]{亩.丧(c);}if 並[c]<=世[c]{乛.丧(c);}}let d=乳(j,亩);let mut 万=[J::MAX;T];for c in 乛.iter(){万[c]=d[c];}万}fn 儁(j:&I,q:F,亩:&[J;T])->C{let d=乳(j,j.丁(q));(0..T).filter(|&c|亩[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亩[c]){俓=>2,俑=>1,俒=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仫{僎,}impl 仫{fn 仩(self,a:C,b:C,d:C)->C{let 仴=(a-b).abs()/2;match self{仫::僎=>a.min(d/2),}}}fn
儧(j:&I,q:F,侥:仫)->[C;T]{let 並=乳(j,G::一(U[q]));let 世=乳(j,G::一(U[1-q]));let d=C::from(並[U[1-q]]);let mut 万=[0;T];for c in 0..T{if 並[c]!=J::MAX&&世[c]!=J::MAX{万[c]=侥.仩(C::from(並[c]),C::from(世[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侈{僨(C),}impl 侈{fn 仩(self,仴:C)->C{match self{侈::僨(乻)=>(乻-仴).max(0).pow(2),}}}type 佉=[C;4];fn 其(j:&I,q:F)->[C;T]{struct 保{丁:G,伭:[佂;T],仜:[佂;T],仍:[C;T],中:[C;T],使:佂,}fn
侂(d:&mut 保,v:F){d.使+=1;d.伭[v]=d.使;d.仜[v]=d.使;d.仍[v]=1;for w in(G::一(v).专()&d.丁).iter(){if d.伭[w]==0{侂(d,w);d.仍[v]+=d.仍[w];d.仜[v]=d.仜[v].min(d.仜[w]);if
d.仜[w]>=d.伭[v]{d.中[v]+=d.仍[w];}}else{d.仜[v]=d.仜[v].min(d.伭[w]);}}}let mut d=保{丁:j.丁(q),伭:[0;T],仜:[0;T],仍:[0;T],中:[0;T],使:0,};let 丳=U[q];if d.丁.test(丳){侂(&mut
d,丳);}d.中[丳]=0;d.中}fn 典(j:&I,q:F)->侑{let 丁=j.丁(q);let 中=其(j,q);let 伙=乳(j,G::一(U[1-q]));let mut 万=侑{且:C::from(丁.count()),丢:j.丢(q),三:j.三(q),丹:C::MAX,仸:冟(j,q)/2,..侑::default()};for
一 in 丁.iter(){if 中[一]>0{万.乴+=1;万.中=万.中.max(中[一]);}if 一!=U[q]&&(G::一(一).专()&丁).count()<=1{万.伿+=1;}万.丹=万.丹.min(C::from(伙[一]));}万}fn 冝(j:&I,q:F,乂:&仕,伳:G)->C{let
伱=C::from((j.丙(q)&伳).count());let s=典(j,q);let o=乂;o.且*s.且+o.丢*s.丢+o.三*s.三-o.中*s.中-o.乴*s.乴-o.伿*s.伿-o.丹*s.丹.min(30)+o.仸*s.仸+o.乩*伱}fn 佫(j:&I)->G{伣::仟(j).佫()}fn
兊(j:&I)->G{let 並=乳(j,G::一(U[0]));let 世=乳(j,G::一(U[1]));let mut 乾=G::P;for c in j.map().丗.iter(){if 並[c]!=J::MAX&&世[c]!=J::MAX&&並[c].abs_diff(世[c])<=2{乾.丧(c);}}乾}fn
仵(j:&I)->[C;T]{let a=乳(j,G::一(U[0]));let b=乳(j,G::一(U[1]));let mut 万=[C::MAX;T];for c in 0..T{if a[c]!=J::MAX&&b[c]!=J::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伀{乩:G,乾:G,予:[C;T],仵:[C;T],习:G,亩:[J;T],}impl 伀{fn 仟(j:&I,乂:&仕)->伀{let 倷=matches!(乂.乌,互::俨);let mut 予=[0;T];if let 互::俚(儕)=乂.乌{for(w,仴)in 予.iter_mut().zip(仵(j)){*w=if
仴==C::MAX{0}else{儕.仩(仴)};}}if let 互::仫(侥)=乂.乌{予=儧(j,j.丟(),侥);}let(六,习)=match 乂.乌{互::侉{..}=>{let r=仵(j);let mut f=G::P;for(c,&仴)in r.iter().enumerate(){if
仴==0{f.丧(c);}}(r,f)}_=>([C::MAX;T],G::P),};伀{予,仵:六,习,亩:if 乂.乌==互::俕{冐(j,j.丟())}else{[J::MAX;T]},乩:if 乂.乩!=0||倷{伣::仟(j).佫()}else{G::P},乾:if 倷{兊(j)}else{G::P},}}}fn
伍(j:&I,q:F,乂:&仕,书:伀)->佉{let 众=冝(j,q,乂,书.乩);match 乂.乌{互::俚(_)|互::仫(_)=>{let 丁=j.丁(q);let 冥:C=丁.iter().map(|c|书.予[c]).sum();[C::from(丁.count()),冥,众,0]}互::侉{仂}=>{let
丁=j.丁(q);let d=乳(j,丁);let 儦:C=书.习.iter().map(|c|C::from(d[c]).min(仂)).sum();[C::from(丁.count()),-儦,众,0]}互::俕=>[C::from(j.丁(q).count()),儁(j,q,&书.亩),众,0,],互::俨=>{let
丙=j.丙(q);let 乩=C::from((丙&书.乩).count());let 乾=C::from((丙&书.乾).count());match 乂.乌{_=>[C::from(j.丁(q).count()),乩,乾,众],}}}}fn 侔(j:&I,丆:&[L])->I{let mut 丄=j.clone();丄.侺(丆);if
丄.丝().is_none(){丄.侺(&[]);}丄}fn 丆(j:&I,为:&[临],东:乊)->K<L>{俏(j,&为[F::from(东.予)%为.len()],东.付,)}fn 偊(j:&I,为:&[临],丌:&[乊],乗:乊,乯:F,)->I{let mut 亲=j.clone();for
与 in 0..乯{if 亲.丝().is_some(){break;}let 东=丌.get(与).copied().unwrap_or(乗);亲=侔(&亲,&丆(&亲,为,东));}亲}fn 冄(j:&I,为:&[临],侚:M)->K<(乊,K<L>)>{let mut 万:K<(乊,K<L>)>
=K::new();for 予 in 0..为.len().min(F::from(J::MAX)){for&付 in&傁{let 东=乊{予:予 as J,付,};let c=丆(j,为,东);if!万.iter().any(|(_,丛)|*丛==c){万.push((东,c));}}}万}fn 僿(j:&I,为:&[临],乗:乊,乯:F,争:F,仆:O<乞>,乂:&仕,)->K<乊>{let
丂=j.丟();let 伹=||仆.is_some_and(|t|乞::now()>=t);let 书=伀::仟(j,乂);let 亽=|丌:&[乊]|伍(&偊(j,为,丌,乗,乯),丂,乂,书);let mut 丑:(佉,K<乊>)=(亽(&[]),K::new());let mut 习:K<(I,K<乊>)>
=vec![(j.clone(),K::new())];for 儘 in 0..乯{let mut 仃:K<(佉,I,K<乊>)> =K::new();let mut 丯:HashMap<Q,F> =HashMap::new();for(偀,丌)in&习{if 伹(){break;}for(东,c)in
冄(偀,为,乂.侚){let 丄=侔(偀,&c);let mut 侞=丌.clone();侞.push(东);let v=伍(&丄,丂,乂,书);let 伍=俀(&丄,丂);match 丯.get(&伍){Some(&丱)if 仃[丱].0>=v=>{}Some(&丱)=>仃[丱]=(v,丄,侞),None=>{丯.insert(伍,仃.len());仃.push((v,丄,侞));}}}}if
仃.is_empty(){break;}仃.sort_by(|a,b|b.0 .cmp(&a.0));仃.truncate(争);let 今=儘+1==乯||伹();for(i,(_,_,丌))in 仃.iter().take(if 今{争}else{1}).enumerate(){if i>0&&伹(){break;}let
v=亽(丌);if v>丑.0{丑=(v,丌.clone());}}if 今{break;}习=仃.into_iter().map(|(_,s,p)|(s,p)).collect();}丑.1}fn 丌(j:&I,为:&[临],乗:乊,乯:F,先:F,仆:O<乞>,乂:&仕,)->K<乊>{let 丂=j.丟();let
书=伀::仟(j,乂);let 亽=|丌:&[乊]|伍(&偊(j,为,丌,乗,乯),丂,乂,书);let mut 丑:(佉,K<乊>)=(亽(&[]),K::new());let mut 争=2;loop{let 串=僿(j,为,乗,乯,争,仆,乂);let v=亽(&串);if v>丑.0{丑=(v,串);}let
伹=仆.is_some_and(|t|乞::now()>=t);if 伹||(仆.is_none()&&争>=先){break;}争*=2;}丑.1}const 僠:Z=7;fn 偅(q:F,亂:M)->临{临{佶:J::MAX,仅:2,佢:18,佐:0,佼:亂&&q==1,佬:亂&&q==0,..临::低}}fn
偓(j:&I,丂:F,亂:M)->C{let mut j=j.clone();let 举=偅(丂,亂);let 世=偅(1-丂,false);loop{if j.丝().is_some()||j.乁()>=僠||亢(&j){break;}let 乡=if j.丟()==丂{&举}else{&世};let
丆=俏(&j,乡,乼::传);j.侺(&丆);}let 並=乳(&j,j.丁(丂));let 丛=乳(&j,j.丁(1-丂));let mut 仲=0;for c in j.map().丗.iter(){match 並[c].cmp(&丛[c]){俓=>仲+=1,俒=>仲-=1,俑=>{}}}仲}fn
免(j:&I,丂:F)->M{偓(j,丂,true)>=偓(j,丂,false)}const 傠:F=4+12;fn 乯(侭:impl BufRead,mut 佰:impl Write,mut 侘:impl FnMut(&str,&str,Z,乞)->乧,)->Result<(),乧>{let mut
之=俩{偏:侭};let Some(first)=之.乆()?else{return Ok(());};let mut 伋=format!("{first}\n");之.take(丵(&first,"mine spot count")?,&mut 伋)?;let mut 与=0;loop{let Some(first)=之.乆()?else{return
Ok(());};let 乑=乞::now();与+=1;let mut 亣=format!("{first}\n");之.take(傠-1,&mut 亣)?;for 买 in["building count","unit count"]{let 乆=之.偑()?;let n=丵(&乆,买)?;亣.push_str(&乆);亣.push('\n');之.take(n,&mut
亣)?;}let 侘=侘(&伋,&亣,与,乑);writeln!(佰,"{}",侘).and_then(|()|佰.flush()).map_err(|仰|format!("turn {}: cannot write the answer: {}",与,仰))?;}}struct 俩<R>{偏:R,}impl<R:BufRead>俩<R>{fn
乆(&mut self)->Result<O<乧>,乧>{let mut 乆=乧::new();match self.偏.read_line(&mut 乆){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(乆.trim_end_matches(['\r','\n']).to_string())),Err(仰)=>Err(format!("cannot read input: {}",仰)),}}fn
偑(&mut self)->Result<乧,乧>{self.乆()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亣:&mut String)->Result<(),乧>{for
_ in 0..n{亣.push_str(&self.偑()?);亣.push('\n');}Ok(())}}fn 丵(乆:&str,买:&str)->Result<F,乧>{match 乆.trim().parse::<F>(){Ok(n)if n<=傶=>Ok(n),_=>Err(format!("bad {} {:?}",买,乆)),}}const
傶:F=144;const 僪:C=3;const 储:C=2;const 傺:F=16;fn 兢(j:&I,万:&mut Vec<L>){let q=j.丟();let mut 亰=俱{s:j.clone(),q,丶:1-q,丕:U[1-q],佡:U[q],与:j.乁(),万,};亰.似();}struct
俱<'a>{s:I,q:F,丶:F,丕:F,佡:F,与:Z,万:&'a mut Vec<L>,}fn 侃(一:F)->(J,J){((一%Y)as J,(一/Y)as J)}fn 侶(两:Z,一:F)->L{let(x,y)=侃(一);L::亥{两,x,y}}fn 偮(七:J,一:F)->L{let(x,y)=侃(一);L::亓{七,x,y}}impl
俱<'_>{fn 似(&mut self){let l=self;if l.仛(){return;}l.亮();if l.仛(){return;}l.五();l.冖();}fn 乙(&self,丒:F,九:F)->C{C::from(self.s.map().乕(丒,九))}fn 乒(&mut self,丘:L)->M{let
乪=self.s.乒(丘);if 乪{self.万.push(丘);}乪}fn 会(&self,丽:&I)->M{丽.丝()==Some(也::亍(self.q))}fn 仛(&mut self)->M{let l=self;if l.s.丝().is_some(){return false;}for
一 in l.s.亡().iter(){if l.乙(一,l.丕)!=1{continue;}let Some((两,_))=l.s.仦(一)else{continue;};let 丘=侶(两,l.丕);let mut 丽=l.s.clone();if 丽.乒(丘)&&l.会(&丽){return l.乒(丘);}}let
Some(乓)=l.儌()else{return false;};let mut 丽=l.s.clone();if!乓.iter().all(|&丘|丽.乒(丘))||!l.会(&丽){return false;}for 丘 in 乓{l.乒(丘);}true}fn 儌(&self)->O<K<L>>{if
self.兞(){debug_assert!(self.偘().is_none());return None;}self.偘()}fn 兞(&self)->M{let l=self;let 三=l.s.三(l.q);let mut 丮=l.s.丁(l.q);let mut 丞=0;while!丮.test(l.丕){丞+=1;let
倬=丮|丮.专();if 10*丞>三||倬==丮{return true;}丮=倬;}false}fn 偘(&self)->O<K<L>>{let l=self;const 俠:C=C::MAX;let 亁=l.s.丷().京();let 久:K<G> =(1..=亁).map(|七|l.s.亅(l.q,七)).collect();let
仯=|一:F|{久.iter().position(|乲|乲.test(一)).map(|丈|(丈 as J+1,10*(丈 as C+1)))};let 丁=l.s.丁(l.q);let mut 上=[俠;T];let mut 乄=[F::MAX;T];let mut 乪=[false;T];for
一 in 丁.iter(){上[一]=0;}loop{let mut 丄:O<F> =None;for 一 in 0..T{if!乪[一]&&上[一]<俠&&丄.is_none_or(|n|上[一]<上[n]){丄=Some(一);}}let Some(一)=丄 else{break;};if 上[一]>l.s.三(l.q){break;}乪[一]=true;if
一==l.丕{break;}for&乃 in&l.s.map().专[0][一]{if 乃==些{break;}let 乃=F::from(乃);if 乪[乃]||丁.test(乃){continue;}let Some((_,亖))=仯(乃)else{continue;};if 上[一]+亖<上[乃]{上[乃]=上[一]+亖;乄[乃]=一;}}}if
上[l.丕]>l.s.三(l.q){return None;}let mut 乓=K::new();let mut 一=l.丕;while!丁.test(一){let(七,_)=仯(一)?;乓.push(偮(七,一));一=乄[一];}乓.reverse();Some(乓)}fn 亞(&self,丰:&I)->C{let(丂,令)=(self.q,self.丶);let
乄=&self.s;let 丵=|乲:G|C::from(乲.count());let 不=丵(丰.丙(丂))-丵(乄.丙(丂));let 佽=丵(乄.丙(令))-丵(丰.丙(令));let 佩=丵(乄.丁(令))-丵(丰.丁(令));let 佦=乄.休(令)-丰.休(令);let 丨=丵(乄.丨()&乄.丙(令))-丵(丰.丨()&丰.丙(令));12*不+20*佽+8*(佩-佽).max(0)+5*佦+25*丨}fn
偟(&self,一:F)->C{let l=self;let 乐=l.s.map().个.test(一);if 乐&&l.s.丷().佑()&&!l.s.丙(l.q).test(一){20}else{0}}fn 倡(&self,丏:C)->M{let l=self;l.s.丅(l.丶).iter().any(|一|l.乙(一,l.佡)<=丏)}fn
亮(&mut self){let l=self;let mut 丅:K<(C,F)> =l.s.亡().iter().map(|一|(l.乙(一,l.丕),一)).collect();丅.sort_unstable();for(人,一)in 丅{if l.s.丝().is_some(){return;}let
Some((两,七))=l.s.仦(一)else{continue;};let 久=l.s.亅(l.q,七);let 乃=l.s.map().专[l.q][一];let mut 丑:O<(C,F)> =None;for&丄 in 乃.iter().take_while(|&&丄|丄!=些){let 丄=F::from(丄);if!久.test(丄){continue;}let
mut 丽=l.s.clone();if!丽.乒(侶(两,丄)){continue;}let 下=if l.会(&丽){100000}else{l.亞(&丽)+10*(人-l.乙(丄,l.丕))+l.偟(丄)};if 丑.is_none_or(|(乻,_)|下>乻){丑=Some((下,丄));}}if
let Some((下,丄))=丑{if 下>0{l.乒(侶(两,丄));}}}}fn 五(&mut self){let l=self;if l.s.丝().is_some(){return;}if l.倡(僪){l.冒();}else{l.丨();}}fn 冒(&mut self){let l=self;if!l.s.丷().伤()||l.s.三(l.q)<亳{return;}let
乃=l.s.map().专[l.q][l.佡];let 且:K<F> =乃.iter().take_while(|&&一|一!=些).map(|&一|F::from(一)).collect();let 举=l.s.丙(l.q);if 且.iter().any(|&一|举.test(一)&&l.s.乥().test(一)){return;}for
一 in 且{let(x,y)=侃(一);if l.乒(L::亙{x,y}){return;}}}fn 丨(&mut self){let l=self;if!l.s.丷().佑(){return;}while l.s.三(l.q)>=亳{let 乀=l.s.map().个&l.s.丙(l.q)&l.s.丁(l.q)&l.s.仚();let
Some(一)=乀.iter().min_by_key(|&一|(l.乙(一,l.佡),一))else{return;};let(x,y)=侃(一);if!l.乒(L::亴{x,y}){return;}}}fn 冖(&mut self){let l=self;let 偒=if l.与<=3{0}else{5};for
_ in 0..傺{if l.s.丝().is_some(){return;}let 三=l.s.三(l.q);if 三<10{return;}let 儹=l.倡(储);let 丮=l.s.伵(l.q);let mut 丑:O<(C,L)> =None;let mut 促:O<(C,L)> =None;let
mut 倃=G::P;for 七 in 1..=l.s.丷().京(){let 久=l.s.亅(l.q,七);let 仌=(丮&久).丐(倃);倃=久;let 亖=10*C::from(七);if 亖>三{continue;}for 一 in 仌.iter(){let 丘=偮(七,一);let mut
丽=l.s.clone();if!丽.乒(丘){continue;}let 严=丽.三(l.q);let 丢=丽.丢(l.q);let 佦=l.s.休(l.丶)-丽.休(l.丶);let 僷=if 佦>0&&儹{严+丢>=0}else{丢>=0&&(严>=偒||佦>0)};if!僷{continue;}let
亞=l.亞(&丽);let 下=亞+l.偟(一)-6*l.乙(一,l.丕)-10*(C::from(七)-1);if 亞>0{if 丑.is_none_or(|(乻,_)|下>乻){丑=Some((下,丘));}}else if 丢>=3&&严>=偒+10&&七==1{if 促.is_none_or(|(乻,_)|下>乻){促=Some((下,丘));}}}}let
Some((_,丘))=丑.or(促)else{return;};if!l.乒(丘){return;}}}}fn 儰(j:&I,万:&mut Vec<L>){万.clear();兢(j,万);}const 乱:C=C::MAX;const 傹:F=8;struct 仼{上:[C;T],乄:[J;T],}fn
佛(j:&I,q:F,亮:M,丕:F)->C{倔(j,q,云(j,q,亮),丕)}fn 倔(j:&I,q:F,云:G,丕:F)->C{let mut 上=乱;伅(j,q,云,|东,主|{if 主.test(丕){上=10*东 as C;}上!=乱});上}fn 倕(j:&I,q:F,云:G,丕:F,丏:C,)->C{let
mut 上=乱;伅(j,q,云,|东,主|{if 10*东 as C>丏{return true;}if 主.test(丕){上=10*东 as C;}上!=乱});上}fn 內(j:&I,q:F,云:G,丬:C,丕:F,丏:C,)->(G,C){let mut 亢=G::P;let mut 上=乱;伅(j,q,云,|东,主|{let
丱=10*东 as C;if 丱>丬&&(丱>丏||上!=乱){return true;}if 丱<=丬{亢|=主;}if 丱<=丏&&上==乱&&主.test(丕){上=丱;}上!=乱&&丱+10>丬});(亢.丐(j.丁(q)),上)}fn 倖(j:&I,q:F,亮:M,丕:F,丏:C,)->C{倕(j,q,云(j,q,亮),丕,丏)}fn
全(j:&I,q:F,云:G,丬:C)->G{let mut 亢=G::P;伅(j,q,云,|东,主|{if 10*东 as C>丬{return true;}亢|=主;false});亢.丐(j.丁(q))}fn 儎(j:&I,q:F,云:G)->[C;T]{let mut 仮=[乱;T];伅(j,q,云,|东,主|{for
一 in 主.iter(){仮[一]=10*东 as C;}false});仮}fn 儨(j:&I,q:F,井:F,丏:C)->O<F>{const 俧:F=40;if 丏/10>=俧 as C{let 丹=仼::主(j,q,false);if 丹.上[井]==乱||丹.上[井]>丏{return None;}return
丹.path(井).first().copied();}let mut 倶=[G::P;俧];let mut 串=None;伅(j,q,G::P,|东,主|{if 10*东 as C>丏{return true;}倶[东]=主;if 主.test(井){串=Some(东);}串.is_some()});let
mut 丞=串?;let mut 一=井;while 丞>0{let 亖=F::from(倸(j,q,一)?);let 乄=丞.checked_sub(亖)?;if 乄==0{return Some(一);}一=(G::乃(一)&倶[乄]).iter().next()?;丞=乄;}None}fn 云(j:&I,q:F,亮:M)->G{if
亮&&q==j.丟(){j.亡()}else{G::P}}fn 伅(j:&I,q:F,云:G,mut 侂:impl FnMut(F,G)->M,){let 亁=j.丷().京();let mut 仯=[G::P;3];let mut 亅=[G::P;3];let mut 丯=G::P;let 伩=j.佞(q);for
七 in 1..=亁{let 乲=伩[F::from(七)-1];亅[F::from(七)-1]=乲;仯[F::from(七)-1]=乲.丐(丯);丯|=乲;}let mut 乎=[j.丁(q),G::P,G::P,G::P];let 児=云&j.丅(q);for 七 in 1..=亁{let 册=児&j.仏(七);乎[0]|=册.专()&亅[F::from(七)-1];}let[mut
乬,mut 佯,mut 侁,mut 俌]=乎;let mut 乪=G::P;for 东 in 0..{let 主=乬.丐(乪);if 侂(东,主){return;}乪|=主;let 丄=主.专().丐(乪);佯|=丄&仯[0];侁|=丄&仯[1];俌|=丄&仯[2];(乬,佯,侁,俌)=(佯,侁,俌,G::P);if
主.is_empty()&&乬.丐(乪).is_empty()&&佯.丐(乪).is_empty()&&侁.丐(乪).is_empty(){break;}}}impl 仼{fn 主(j:&I,q:F,亮:M)->仼{let 亁=F::from(j.丷().京());let mut 久=[G::P;3];let
伩=j.佞(q);久[..亁].copy_from_slice(&伩[..亁]);let 丁=j.丁(q);let 专=&j.map().专[0];let mut 上=[乱;T];let mut 乄=[些;T];let mut 乎=[G::P;4];for 一 in 丁.iter(){上[一]=0;}乎[0]=丁;if
亮&&q==j.丟(){for 丒 in j.亡().iter(){let Some(七)=j.冚(丒)else{continue;};let 丞=G::一(丒).专()&久[F::from(七)-1];for 一 in 丞.iter(){上[一]=0;}乎[0]|=丞;}}let mut 做=G::P;let
mut 严=乎[0].count();let mut 东=0;while 严>0{let 人=乎[东%4];乎[东%4]=G::P;for 一 in 人.iter(){严-=1;做.丧(一);for&丄 in&专[一]{if 丄==些{break;}let 丄=F::from(丄);if 做.test(丄)||丁.test(丄){continue;}let
Some(七)=久[..亁].iter().position(|乲|乲.test(丄))else{continue;};let 俍=上[一]+10*(七 as C+1);if 俍<上[丄]{if 上[丄]==乱{严+=1;}else{乎[(上[丄]/10)as F%4].clear(丄);}乎[(俍/10)as
F%4].丧(丄);上[丄]=俍;乄[丄]=一 as J;}}}东+=1;}仼{上,乄}}fn path(&self,丕:F)->K<F>{let mut path=K::new();if 丕>=T||self.上[丕]==乱{return path;}let mut 一=丕;while self.乄[一]!=些{path.push(一);一=F::from(self.乄[一]);}path.reverse();path}}struct
佅{丆:K<L>,上:C,}fn 倸(j:&I,q:F,一:F)->O<J>{(1..=j.丷().京()).find(|&七|j.佖(q,七,一))}fn 公(乚:&mut I,丂:F,井:F,丬:C,丆:&mut Vec<L>,亇:&mut i64,)->M{loop{if 乚.丝()==Some(也::亍(丂)){return
true;}if 乚.丙(丂).test(井)&&乚.丁(丂).test(井){return true;}let Some(一)=儨(乚,丂,井,丬-*亇)else{return false;};let Some(七)=倸(乚,丂,一)else{return false;};let 丘=L::亓{七,x:(一%Y)as
J,y:(一/Y)as J,};if!乚.乒(丘){return false;}*亇+=10*C::from(七);丆.push(丘);}}fn 倀(j:&I,丂:F,儯:&[F],丬:C)->O<佅>{let mut 乚=j.clone();let mut 丆=K::new();let mut 亇=0;for&井
in 儯{if!公(&mut 乚,丂,井,丬,&mut 丆,&mut 亇){return None;}}(亇<=丬).then_some(佅{丆,上:亇,})}fn 冗(j:&I,丂:F,丕:F)->C{let 丗=j.map().丗;let 丙=j.丙(丂)&丗;let 佘=|mut 乇:G|loop{let
丄=乇|(乇.专()&丙);if 丄==乇{return 乇;}乇=丄;};let mut 乇=佘(j.丁(丂));let mut 丞=0;while!乇.test(丕){let 主=乇.专().丐(乇)&丗;if 主.is_empty(){return C::MAX/20;}乇=佘(乇|主);丞+=1;}丞}fn
依(j:&I,丕:F,丬:C)->O<佅>{if 丬<0||j.丝().is_some()||丕>=T||j.map().乷.test(丕){return None;}let 丂=j.丟();if j.丙(丂).test(丕)&&j.丁(丂).test(丕){return Some(佅{丆:K::new(),上:0,});}if
10*冗(j,丂,丕)>丬{return None;}let mut 丑=倀(j,丂,&[丕],丬);let first=仼::主(j,丂,false);let mut 乥:K<F> =(j.乥()&j.丙(1-丂)).iter().filter(|&乤|乤!=丕&&first.上[乤]!=乱).collect();乥.sort_by_key(|&乤|(j.map().乕(乤,丕),乤));乥.truncate(傹);for
乤 in 乥{if let Some(乓)=倀(j,丂,&[乤,丕],丬){if 丑.as_ref().is_none_or(|乻|乓.上<乻.上){丑=Some(乓);}}}丑}const 傸:F=20000;#[derive(Clone)]struct 仹{丆:K<L>,上:C,且:C,丅:C,五:C,丢:C,业:C,}#[derive(Default)]struct
侊(Q);impl std::hash::Hasher for 侊{fn finish(&self)->Q{self.0^(self.0>>29)}fn write(&mut self,儈:&[J]){let mut 亾=儈.chunks_exact(8);for 交 in&mut 亾{let mut
借=[0u8;8];借.copy_from_slice(交);self.write_u64(Q::from_le_bytes(借));}for&儇 in 亾.remainder(){self.write_u64(Q::from(儇));}}fn write_u64(&mut self,交:Q){self.0=(self.0
.rotate_left(5)^交).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,交:F){self.write_u64(交 as Q);}}struct 侌{且:C,丅:C,五:C,}fn 倰(j:&I,q:F)->侌{let
丁=j.丁(q);let 丅=j.丅(q)&丁;let 下=偰(j,丅);侌{且:C::from(丁.count()),丅:下,五:C::from(((j.丨()|j.乥())&丁).count()),}}struct 俴{丂:F,伛:G,乄:侌,丢:C,享:F,丬:C,伓:F,path:K<L>,串:K<仹>,index:HashMap<伟,F,BuildHasherDefault<侊>>,}type
伟=[Q;3];fn 冦(mut 亻:伟,一:F)->伟{亻[一/64]|=1<<(一%64);亻}impl 俴{fn 倜(&mut self,乚:&I,今:O<F>,佽:伟,上:C,)->M{let l=self;let 丂=l.丂;let 仌=match 今{None=>乚.伵(丂),Some(一)=>G::乃(一),}&l.伛;let
仌=仌.丐(乚.丙(丂));let mut 久=[G::P;3];let 亁=F::from(乚.丷().京());久[..亁].copy_from_slice(&乚.佞(丂)[..亁]);for 一 in 仌.iter(){let 亁=F::from(乚.丷().京());let Some(丈)=久[..亁].iter().position(|乲|乲.test(一))else{continue;};let
七=丈 as J+1;let 亖=10*C::from(七);if 上+亖>l.丬{continue;}if l.伓>=傸{return false;}l.伓+=1;let mut 丄=乚.clone();let 丘=L::亓{七,x:(一%Y)as J,y:(一/Y)as J,};if!丄.乒(丘){continue;}l.path.push(丘);let
丧=冦(佽,一);l.兩(&丄,丧,上+亖);let 儗=l.path.len()<l.享&&丄.丝().is_none();let 儭=!儗||l.倜(&丄,Some(一),丧,上+亖);l.path.pop();if!儭{return false;}}true}fn 兩(&mut self,丰:&I,丧:伟,上:C){let
l=self;let 亼=1-l.丂;let 乬=倰(丰,亼);let 且=l.乄.且-乬.且;let 丅=l.乄.丅-乬.丅;if 且<=0&&丅<=0{return;}let 五=l.乄.五-乬.五;let 丢=丰.丢(l.丂)-l.丢;let 冪=丰.丝()==Some(也::亍(l.丂));let
业=if 冪{C::MAX/2}else{3*且+丅+10*五+2*丢-上};if let Some(&丱)=l.index.get(&丧){if 上>=l.串[丱].上{return;}}let 中=仹{丆:l.path.clone(),上,且,丅,五,丢,业,};match l.index.get(&丧){Some(&丱)=>l.串[丱]=中,None=>{l.index.insert(丧,l.串.len());l.串.push(中);}}}}fn
儐(j:&I,享:F,丬:C,丏:F)->K<仹>{丼(j,享,丬,丏).0}fn 丼(j:&I,享:F,丬:C,丏:F)->(K<仹>,F){if j.丝().is_some()||享==0||丏==0{return(K::new(),0);}let 丂=j.丟();let 亼=1-丂;let mut
似=俴{丂,伛:j.丙(亼)|j.丙(亼).专(),乄:倰(j,亼),丢:j.丢(丂),享,丬,伓:0,path:K::new(),串:K::new(),index:HashMap::default(),};似.倜(j,None,[0;3],0);let 伓=似.伓;let mut 串=似.串;串.sort_by(|a,b|b.业.cmp(&a.业).then(a.上.cmp(&b.上)));串.truncate(丏);(串,伓)}const
仁:C=1000000;const 侎:C=200;fn 偝(j:&I,q:F)->[C;5]{let 丁=j.丁(q);俁(j,q,侲(j,j.丅(q)&丁))}fn 俁(j:&I,q:F,乿:[C;3])->[C;5]{let 丁=j.丁(q);[j.三(q),3*j.丢(q),4*C::from(丁.count()),10*乿[0]+20*乿[1]+30*乿[2],10*C::from((j.乥()&丁).count()),]}fn
侲(j:&I,且:G)->[C;3]{[1,2,3].map(|七|C::from((且&j.仏(七)).count()))}fn 偰(j:&I,且:G)->C{let 乿=侲(j,且);10*乿[0]+20*乿[1]+30*乿[2]}fn 债(j:&I,q:F,乺:G)->C{let 丏=j.三(q)+j.丢(q)+侎;倧(j,q,倕(j,q,乺,U[1-q],丏),)}fn
倹(j:&I,q:F,乺:G)->(C,G){let 丬=j.三(q)+j.丢(q);let(丹,上)=內(j,q,乺,丬,U[1-q],丬+侎,);(倧(j,q,上),丹)}fn 倧(j:&I,q:F,上:C)->C{if 上==乱{return C::MIN;}j.三(q)+j.丢(q)-上}fn
佳(伐:C)->C{伐.clamp(-侎,0)}fn 儢(j:&I,q:F,乺:[G;2],)->(C,[C;2]){let 丛=1-q;儡(j,q,||{[债(j,q,乺[0]),债(j,丛,乺[1]),]})}fn 光(j:&I,q:F,丕:F)->M{let 不=j.丙(q);let 三=j.三(q)+C::from(不.count())+4*C::from((不&j.丨()).count());let
丞=三.max(0)/10;let 亜=亜(丕);if 丞+1>=亜.len()as C{return true;}let 丞=丞 as F;!(不&亜[丞]).is_empty()||!(j.丅(q)&亜[丞+1]).is_empty()}fn 儋(j:&I,q:F)->M{if q!=j.丟()||j.丝().is_some(){return
false;}let 丕=U[1-q];let 三=j.三(q);let 丞=三.max(0)/10;let 亜=亜(丕);if 丞+1<亜.len()as C{let 丞=丞 as F;if(j.丙(q)&亜[丞]).is_empty()&&(j.丅(q)&亜[丞+1]).is_empty(){return
false;}}倖(j,q,true,丕,三)!=乱}fn 亜(丕:F)->&'static[G;2*Y-1]{static 偼:冬<[[G;2*Y-1];2]> =冬::new();let 仭=偼.get_or_init(||{let mut 万=[[G::P;2*Y-1];2];for(q,亜)in
万.iter_mut().enumerate(){let(儷,儸)=(U[q]%Y,U[q]/Y);for 一 in 0..T{let d=(一%Y).abs_diff(儷)+(一/Y).abs_diff(儸);for 僾 in 亜.iter_mut().skip(d){僾.丧(一);}}}万});&仭[F::from(丕!=U[0])]}fn
儡(j:&I,q:F,亠:impl FnOnce()->[C;2],)->(C,[C;2]){let 仠=[偝(j,q),偝(j,1-q)];倢(j,q,&仠,亠)}fn 倢(j:&I,q:F,仠:&[[C;5];2],亠:impl FnOnce()->[C;2],)->(C,[C;2]){let 丛=1-q;match
j.丝(){Some(也::亍(佀))=>{return(if 佀==q{仁}else{-仁},[0,0])}Some(也::佇)=>return(0,[0,0]),None=>{}}let mut 业=仠[0].iter().sum::<C>()-仠[1].iter().sum::<C>();if
q==j.丟()&&光(j,丛,U[q]){let mut 丄=j.clone();丄.佝();if 丄.丝().is_none()&&倖(&丄,丛,true,U[q],丄.三(丛))!=乱{业-=仁/2;}}let 亠=亠();(业+佳(亠[0])-佳(亠[1]),亠)}
