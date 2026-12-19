// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 伩=u16;type Y=u32;type Z=u64;type 企=u128;type 伨=i32;type C=i64;type 乨=f64;type M=bool;type 乜=String;type 乖=Instant;type K<T>=Vec<T>;type
P<T>=Option<T>;use std::cell::RefCell as 依;use std::cmp::Ordering::Equal as 侞;use std::cmp::Ordering::Greater as 侟;use std::cmp::Ordering::Less as 侠;use
std::cmp::Reverse as 伂;use std::env::var as 儽;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::collections::hash_map::DefaultHasher;use
std::hash::BuildHasherDefault;use std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use
std::time::{Duration,Instant};const 偏:M=true;fn 僐(j:&I,q:F,伣:C,丱:G,乊:C)->M{let 丁=j.丣();let 久=1-丁;let 俭=偏&&乊<=j.丌(久)+2*j.丢(久).max(0);let 伀=G::q(q)|G::q(q).专();if!俭&&(伀&丱).is_empty(){return
false;}let(x,y)=亍(q);let mut 个=j.clone();if!个.乇(L::于{x,y}){return false;}if 侘(&个,丁)<伣{return true;}俭&&伿(&个,久,false,T[丁])>乊}const 偵:J=2;const 傄:J=1;const
倿:J=2;const 倷:M=false;fn 倖(j:&I,久:F)->[C;O]{傰(j,久,乬(j,久))}fn 俗(丨:G,仑:&[C;O])->G{let 优=丨.iter().map(|q|仑[q]).max();let mut 下=G::Q;for q in 丨.iter(){if Some(仑[q])==优{下.丧(q);}}下}fn
傴(j:&I,丁:F,僞:G,q:F)->M{let 伙=!j.丗(丁).上(q)&&!j.丗(1-丁).上(q);伙&&(G::q(q).专()&僞.丘(j.丗(丁))).is_empty()}const 偞:F=4;const 侤:F=5;#[derive(Clone)]enum 丹{仠(L),亻(K<L>),}impl
丹{fn 丆(&self)->&[L]{match self{丹::仠(丒)=>std::slice::from_ref(丒),丹::亻(丆)=>丆,}}}fn 亍(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 俦(j:&I,万:&mut Vec<丹>){万.clear();if
j.丟().is_some(){return;}let 丁=j.丣();let 云=j.丶().亚();let mut 丰=[G::Q;4];for 七 in 1..=云{丰[F::from(七)]=j.乗(丁,七);}for 不 in j.些().iter(){let Some((丠,七))=j.仍(不)else{continue;};let
主=G::q(不).专()&丰[F::from(七)];for 乕 in 主.iter(){let(x,y)=亍(乕);万.push(丹::仠(L::五{丠,x,y}));}}let 丌=j.丌(丁);let 丂=j.丂(丁);let 乥=j.付(丁);let 儫=match 偵{0=>乥,1=>{let
伊=j.map().丕.丘(丂).专()&丂;乥.丘(丂)|伊}_=>乥.丘(丂),};for 七 in 1..=云{let 丈=10*C::from(七);if 丌<丈{break;}let mut 且=儫&丰[F::from(七)];for 僠 in 1..七{且=且.丘(丰[F::from(僠)]);}let
儔=倷&&七==1&&j.乁()>=伲;for q in 且.iter(){if 儔&&傴(j,丁,丰[1],q){continue;}let(x,y)=亍(q);万.push(丹::仠(L::亇{七,x,y}));}}if 丌>=亡{let 丼=j.丗(丁)&乥&j.仓();if j.丶().伷(){let
mut 丨=丼&j.map().丨;if 丨.count()>=2{丨=俗(丨,&倖(j,1-丁));}for q in 丨.iter(){let(x,y)=亍(q);万.push(丹::仠(L::亢{x,y}));}}if j.丶().伈(){let 伊=j.map().丕.丘(j.丗(丁)).专();let
且=(丼&伊).丘(j.map().丨);let 丱=丱(j,1-丁);let 伣=C::from((丱&j.丂(丁)).count());let 乊=伿(j,1-丁,false,T[丁]);let 乃={G::Q};for q in 且.iter().filter(|&q|{let 伀=G::q(q)|G::q(q).专();!(伀&乃).is_empty()||僐(j,q,伣,丱,乊)}){let(x,y)=亍(q);万.push(丹::仠(L::于{x,y}));}}}let
像=match 傄{1=>亡,2=>10,_=>C::MAX,};if 丌>=像{let 丱=丱(j,1-丁);let 伙=j.map().丕.丘(j.丗(丁)|j.丗(1-丁));for 不 in(j.些()&丱).iter(){let Some((丠,七))=j.仍(不)else{continue;};let
主=G::q(不).专()&丰[F::from(七)]&伙;let(佾,使)=亍(不);let 佃={if j.map().丨.上(不){continue;}L::于{x:佾,y:使}};for 乕 in 主.iter(){let(x,y)=亍(乕);万.push(丹::亻(vec![L::五{丠,x,y},佃]));}}}if
丌>=亡&&j.丶().伈(){僆(j,&丰,万);}for 丳 in 俚(j,侤,丌,偞){if 丳.丆.len()>1{万.push(丹::亻(丳.丆));}}if let Some(乊)=佶(j,T[1-丁],丌){if 乊.丆.len()>1{万.push(丹::亻(乊.丆));}}}fn 僆(j:&I,丰:&[G;4],万:&mut
Vec<丹>){let 丁=j.丣();let 久=1-丁;let 丱=丱(j,久);let 丫=j.丗(丁);let 严=j.丗(久);let 伊=严.专();let 丨=j.map().丨;for 不 in(j.些()&丱&j.丂(丁)).iter(){if 丨.上(不){continue;}let
Some((丠,七))=j.仍(不)else{continue;};let 傡=j.map().乌(不,T[久]);let 主=G::q(不).专()&丰[F::from(七)];let(佾,使)=亍(不);for 乕 in 主.iter(){let 佯=match 倿{1=>丫.上(乕)&&j.map().乌(乕,T[久])>傡,2=>丫.上(乕)&&伊.上(乕),_=>丫.上(乕)||(严.上(乕)&&乕!=T[久]),};if!佯{continue;}let(x,y)=亍(乕);万.push(丹::亻(vec![L::五{丠,x,y},L::于{x:佾,y:使},]));}}}const
伲:Y=9;const 侱:J=2;const 傐:C=5;fn 乬(j:&I,一:F)->G{侉(j,一,侱)}fn 侉(j:&I,一:F,不:J)->G{let mut 乬=G::Q;if 不>3{return 乬;}for 七 in 不.max(1)..=3{乬|=j.仝(七);}乬&j.丄(一)&j.丂(一)}fn
丱(j:&I,买:F)->G{let 丯=j.丌(买)+j.丢(买);僾(j,买,乬(j,买),丯)}fn 仕(j:&I,一:F)->G{丱(j,1-一)&j.丂(一)}fn 侘(j:&I,一:F)->C{C::from(仕(j,一).count())}const 侰:C=4;fn 僥(且:C)->C{且/侰}const
偩:C=100;fn 丩(j:&I,一:F,仕:G)->C{let 丂=j.丂(一);let 便=j.丩()&丂;let safe=C::from(便.丘(仕).count());let 乃=C::from((便&仕).count());let 且=C::from(丂.count());let 俅=if
j.乁()<=值{且/倻+债}else{僥(且)};俅*safe+俅*偩*乃/100}fn 倞(j:&I,一:F)->C{{return 0;}}const 值:Y=15;const 债:C=6;const 倻:C=侰;const 偿:C=2;const 傀:J=3;fn 倨(j:&I,一:F)->C{let
丂=j.丂(一);let 久={j.丂(1-一)};let[a,b,c]=丂.伦();let[e,f,g]=久.伦();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^一
as Z).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let 三=(hash as F)&(侺-1);傚.with(|佴|{let mut 佴=佴.borrow_mut();let 伡=&mut 佴[三];if 伡.0==丂&&伡.1==久&&伡.2==一
as J+1{return 伡.3;}let 丛={let 丕=j.map().丕;let mut 乥=久&丕;for _ in 0..傀{乥=(乥|乥.专())&丕;}儵(丂,T[一],乥)};*伡=(丂,久,一 as J+1,丛);丛})}const 侺:F=1<<15;thread_local!{static
傚:依<K<(G,G,J,C)>> =依::new(vec![(G::Q,G::Q,0,0);侺]);}fn 僺(丂:G)->G{let n=丂.体();let s=丂.佔();let e=丂.們();let w=丂.倒();let 僪=e.体();let 僫=w.体();let 儉=e.佔();let
儞=w.佔();let 僘=[n&僪&e,e&儉&s,s&儞&w,w&僫&n];let 亹=|a:G,b:G|(a|b).丘(a&b);let 侽=|[a,b,c,d]:[G;4]|{let(倌,俈)=(亹(a,b),a&b);let(倍,俊)=(亹(c,d),c&d);let t=倌&倍;let 俉=亹(俈,俊);(亹(倌,倍),亹(俉,t),(俈&俊)|(t&俉))};let(僑,俩,僒)=侽([n,e,s,w]);let(傼,保,傽)=侽(僘);let
係=傼.丘(僑);let 倭=亹(俩,保);let 傱=亹(倭,係);let 傢=保.丘(俩)|係.丘(倭);let 傲=亹(亹(僒,傽),傢);丂&(傱|傲)}fn 儵(丂:G,争:F,乥:G)->C{if!丂.上(争){return 0;}let 乱=丂.count();let mut 亳=0i64;let
mut 优=0i64;for v in(僺(丂)&乥).iter(){if v==争{continue;}let 乮=丂.丘(G::q(v));let mut 乭=G::q(争);loop{let 丅=(乭|乭.专())&乮;if 丅==乭{break;}乭=丅;}let 丳=C::from(乱-1-乭.count());if
丳>0{亳+=4;优=优.max(4*丳);}}(亳+优)/4}fn 儍(j:&I,一:F)->C{偿*(倨(j,1-一)-倨(j,一))}fn 俛(j:&I,一:F)->C{if j.丌(一)+j.丢(一)>=0{return 0;}供(j,j.丄(一)&j.丂(一))}const 偝:C=15;const
傘:[C;2]=[3,1];const 傖:[C;2]=[4,20];fn 儜(j:&I,一:F)->[C;2]{let 丄=j.丄(一)&j.丂(一);[2,3].map(|七|C::from((丄&j.仝(七)).count()))}fn 倝(j:&I,一:F)->C{let[値,儣]=儜(j,一);let
促=|七:F|(3-傘[七])*傖[七];-偝*値+促(0)*値+促(1)*儣}const 偎:C=0;const 偑:C=2;const 偐:C=100;fn 倗(仴:C)->C{if 仴<0{return 0;}偎+偑*仴.min(偐)/2}const 佨:J=2;const 偔:C=2;const
侭:C=4;const 偓:J=3;fn 亲(j:&I,一:F)->C{let 丕=j.map().丕;let mut 丄=G::Q;for 七 in 1..=偓.min(3){丄|=j.仝(七);}let 丄=丄&j.丄(一)&j.丂(一);let mut 亸=丕.丘(j.丗(一));let mut
仒=G::Q;let mut 主=0;for 乌 in 1..=侭{亸=(亸|亸.专())&丕;let 仂=(丄&亸).丘(仒);主+=(乌-1)*C::from(仂.count());仒|=仂;}主+=侭*C::from(丄.丘(仒).count());偔*主}const 傋:C=2;const 傈:Y=9;const
傇:C=3;const 傉:M=false;const 傊:C=0;fn 佗(j:&I,一:F)->C{儝(j,一,(傋,傈,傇,傉,傊),)}fn 儝(j:&I,一:F,(业,不,亮,佃,俿):(C,Y,C,M,C),)->C{if 业==0||j.乁()<不{return 0;}let 丕=j.map().丕;let
mut 丄=j.丄(一)&j.丂(一)&j.仝(1);if 佃{let mut 乥=j.丄(1-一);for _ in 0..2{乥=(乥|乥.专())&丕;}丄=丄.丘(乥);}if 丄==G::Q{return 0;}let 倠=j.乗(一,1).丘(j.丗(一));let 億=j.丗(一)|倠;let
mut 亸=倠;let mut 仒=G::Q;let mut 主=0;let mut 倀=0;for 乌 in 1..亮{亸=(亸|亸.专())&億;let 仂=(丄&亸).丘(仒);主+=(乌-1)*C::from(仂.count());if 乌==1&&俿!=0&&一==j.丣(){倀=C::from((仂&j.些()).count());}仒|=仂;}主+=(亮-1)*C::from(丄.丘(仒).count());业*主+俿*倀}fn
亰(j:&I,一:F)->C{{return 0;}}fn 俘(j:&I,一:F)->C{{return 0;}}fn 倕(j:&I,一:F,仕:G)->C{{return 0;}}const 偘:C=5;const 偙:C=6;fn 仆(j:&I,一:F)->C{if j.乁()<伲{return
0;}let 僱=j.丄(一)&j.丂(一)&j.仝(1);偙*(C::from(僱.count())-偘).max(0)}const 備:C=8;fn 乘(j:&I,一:F)->(G,G){let 丂=j.丂(一);let 亘=丂&j.丗(1-一).专();let 乳=j.乳()&丂;(亘,亘&(乳|乳.专()))}fn
倧(j:&I,一:F)->C{備*C::from(乘(j,一).1 .count())}const 偅:C=4;const 偄:C=0;const 偆:Y=14;const 偃:C=2;fn 仞(j:&I,一:F)->C{{return 0;}}struct 侬{丕:G,乵:G,九:G,}thread_local!{static
假:依<P<侬>> =const{依::new(None)};}fn 僌(j:&I)->(G,G){假.with(|q|{let mut 乛=q.borrow_mut();let 丕=j.map().丕;if 乛.as_ref().is_none_or(|z|z.丕!=丕){let 仛=仛(j);let
mut 乵=G::Q;for c in 丕.iter(){if 仛[c]<=偃{乵.丧(c);}}*乛=Some(侬{丕,乵,九:佊(j),});}乛.as_ref().map_or((G::Q,G::Q),|z|(z.乵,z.九))})}fn 仁(j:&I,一:F)->C{if j.乁()>偆{return
0;}let(乵,九)=僌(j);let mut 乱=0;let 东=|义:G|C::from(义.count());let(丷,严)=(j.丂(一),j.丂(1-一));乱+=偅*(东(丷&乵)-东(严&乵));乱+=偄*(东(丷&九)-东(严&九));乱}fn 僉(j:&I,一:F)->C{{return
0;}}const 侷:F=17;const 傛:[C;侷]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn 亊(佛:C,份:C)->C{if 份==100{佛}else{佛*份/100}}fn 僁(j:&I,一:F)->C{僂(j,一,&傛)}#[inline(always)]fn
僂(j:&I,一:F,w:&[C;侷])->C{let 乬=[侉(j,一,佨),侉(j,1-一,佨),];let 俥=侱==佨;let mut 侏=[G::Q;2];let(両,亩)=if 俥{俠(j,一,||{let(丫,僳)=俳(j,一,乬[0]);let(严,儡)=俳(j,1-一,乬[1]);侏=[僳,儡];[丫,严]})}else{僃(j,一,乬)};let
倘=倗(亩[0])-倗(亩[1]);if j.丟().is_some(){return 両+倘;}let mut 両=両+亊(倘,w[6]);if w[..6].iter().any(|&x|x!=100){let 丫=侒(j,一);let 严=侒(j,1-一);for i in 0..5{let 低=丫[i]-严[i];両+=亊(低,w[i])-低;}let
倄=住(亩[0])-住(亩[1]);両+=亊(倄,w[5])-倄;}let(丫,严)=if 俥{(侏[1]&j.丂(一),侏[0]&j.丂(1-一),)}else{(仕(j,一),仕(j,1-一))};let 伣=C::from(严.count())-C::from(丫.count());両-佗(j,一)+佗(j,1-一)-亰(j,一)+亰(j,1-一)-俘(j,一)+俘(j,1-一)-仆(j,一)+仆(j,1-一)-倞(j,一)+倞(j,1-一)+倕(j,一,丫)-倕(j,1-一,严)+亊(-2*俛(j,一)+2*俛(j,1-一),w[7])+亊(儍(j,一),w[8])+亊(倝(j,一)-
倝(j,1-一),w[9],)+亊(-亲(j,一)+亲(j,1-一),w[10])+亊(傐*伣/4,w[11])+亊(丩(j,一,丫)-丩(j,1-一,严),w[12],)+亊(倧(j,一)-倧(j,1-一),w[13])+亊(仁(j,一),w[14])+亊(仞(j,一),w[15])+亊(僉(j,一),w[16])}const
偨:Y=16;const 偖:J=0;const 倽:J=0;const 倾:Y=20;const 傂:J=0;fn 信(丏:Y)->M{(伲..=倾).contains(&丏)}fn 僖(丏:Y)->M{(伲..=偨).contains(&丏)}fn 儆(j:&I)->G{let 丁=j.丣();(j.丂(丁)&j.仓()&j.map().丨).丘(丱(j,1-丁))}fn
傯(j:&I)->P<F>{let 丨=儆(j);if 丨.is_empty(){return None;}let 仑=倖(j,1-j.丣());俗(丨,&仑).iter().next()}fn 儕(j:&I)->(I,K<L>){let mut 个=j.clone();let mut 丩=K::new();{return(个,丩);}}fn
僗(j:&I)->(I,K<L>){let mut 个=j.clone();let mut 丩=K::new();{return(个,丩);}}fn 儊(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 伸(j:&I,丆:&[L])->P<I>{let
mut 丅=j.clone();丆.iter().all(|&c|丅.乇(c)).then_some(丅)}fn 儩(j:&I,与:&[L])->K<L>{let 丁=j.丣();let mut 与=与.to_vec();for i in 0..与.len(){if!matches!(与[i],L::于{..}){continue;}let
mut 倫=与.clone();倫.remove(i);let(Some(倪),Some(倬))=(伸(j,&与),伸(j,&倫))else{continue;};if 侘(&倬,丁)>侘(&倪,丁)||伿(&倬,1-丁,false,T[丁])<伿(&倪,1-丁,false,T[丁]){continue;}let
Some(乆)=伸(j,&与[..i]).and_then(|丵|傯(&丵))else{continue;};let(x,y)=亍(乆);let mut 串=与.clone();串[i]=L::亢{x,y};if 伸(j,&串).is_some(){与=串;}}与}struct 傎{兂:傕,丄:K<(Y,F,[J;偗])>,}const
伪:F=1;const 偺:F=0;const 侧:P<F> =None;const 倸:乨=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亁{令,伭,侫,}#[derive(Clone,Copy)]struct 估{事:Y,亂:F,仈:F,他:亁,丼:M,}const
偫:乨=1000.0;const 偂:企=50;const 停:乨=4000.0;const 偛:P<估> =Some(估{事:100,亂:2,仈:2,他:亁::令,丼:true,});const 偦:F=8*伪;const 偹:F=3*伪;const 偟:F=32*伪;const 偻:Z=300*伪
as Z;const 倶:乨=0.75;const 偋:P<Y> =Some(7);const 偉:M=false;const 偈:C=10;const 偊:Y=6;#[derive(Clone,Copy)]struct 乐{乓:P<乖>,中:P<乖>,之:P<乖>,亄:Z,}#[derive(Default)]struct
伳{丆:K<L>,佹:F,亥:Z,丙:F,两:F,俍:F,亦:F,両:P<C>,举:M,倛:M,伝:F,}#[derive(Clone)]struct 乺{丆:K<L>,伎:C,}struct 亭{丆:K<L>,丝:I,first:P<Z>,丐:P<K<乺>>,}type 仟=HashMap<Z,C,BuildHasherDefault<DefaultHasher>>;struct
仢{丁:F,乽:M,丑:乐,亥:Z,们:仟,仉:P<K<丹>>,佖:M,乎:P<伃>,仩:(F,F),亷:K<(F,C)>,}const 傆:C=0;const 偷:C=25;const 倱:M=true;const 倰:M=false;const 倯:P<J> =None;fn 亷(j:&I,丁:F)->K<(F,C)>{j.丄(1-丁).iter().filter_map(|q|{j.仍(q).map(|(_,七)|(q,10*C::from(七)))}).collect()}fn
儁(亷:&[(F,C)],丝:&I,丁:F)->C{let(丫,严)=(丝.丗(丁),丝.丂(1-丁));亷.iter().filter(|&&(q,_)|丫.上(q)||!严.上(q)).map(|&(_,丈)|丈).sum()}fn 傦(j:&I,丙:&[乺],万:&mut Vec<丹>){let
仈=丙.iter().map(|乚|乚.丆.as_slice());傧(j,仈,(倱,倰,倯),万,);}fn 傧<'a>(j:&I,仈:impl Iterator<Item=&'a[L]>,(乳,专,七):(M,M,P<J>),万:&mut Vec<丹>,){let 丁=j.丣();let 丷=j.丂(丁);let
mut 伒=G::Q;for 乚 in 仈{for 丒 in 乚{if let L::亇{x,y,..}|L::五{x,y,..}=*丒{let q=F::from(y)*U+F::from(x);if 丷.上(q){伒|=G::q(q);}}}}if 伒.is_empty(){return;}let
丼=j.仓()&丷;let 丌=j.丌(丁);let 倅=|丒:L,万:&mut Vec<丹>|{if!万.iter().any(|a|a.丆()==[丒]){万.push(丹::仠(丒));}};if 乳&&丌>=亡&&j.丶().伈(){let mut 且=伒;if 专{且|=伒.专();}for
q in(且&丼).丘(j.map().丨).iter(){let(x,y)=亍(q);倅(L::于{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.丶().亚()){if 丌>=10*C::from(七){for q in(伒&丼).iter(){let(x,y)=亍(q);倅(L::亇{七,x,y},万);}}}}fn
佱(j:&mut I,丆:&[L])->M{丆.iter().all(|&丒|j.乇(丒))}fn 乻(丆:&[L])->Z{let mut hash:Z=0xcbf29ce484222325;for 丒 in 丆{let(亃,a,b,c)=match*丒{L::五{丠,x,y}=>(1,Z::from(丠),x,y),L::亇{七,x,y}=>(2,Z::from(七),x,y),L::亢{x,y}=>(3,0,x,y),L::于{x,y}=>(4,0,x,y),};let
仿=亃|a<<8|Z::from(b)<<40|Z::from(c)<<48;hash=(hash^仿).wrapping_mul(0x0100000001b3);}hash}fn 伶(丝:&I,乚:&[L])->I{let mut 丅=丝.clone();丅.休();for&丒 in 乚{丅.乇(丒);}丅.休();丅}fn
仃(j:&I)->P<K<L>>{let 丁=j.丣();let 世=T[1-丁];let 仾=|串:&I|串.丟()==Some(乸::亖(丁));for q in j.些().iter(){if j.map().乌(q,世)!=1{continue;}let Some((丠,_))=j.仍(q)else{continue;};let(x,y)=亍(世);let
丒=L::五{丠,x,y};let mut 串=j.clone();if 串.乇(丒)&&仾(&串){return Some(vec![丒]);}}let 乊=佶(j,世,j.丌(丁))?;let mut 串=j.clone();(佱(&mut 串,&乊.丆)&&仾(&串)).then_some(乊.丆)}fn
儛(j:&I,一:F,习:C)->M{let 丈=俕(j,一,j.丄(一),T[1-一]);丈!=乩&&j.丌(一)+习*j.丢(一)>=丈}fn 倜(j:&I)->M{let 丁=j.丣();{return false;}}impl 仢{fn 俆(&self,丝:&I)->M{self.佖&&丝.丟()!=Some(乸::亖(self.丁))&&!儛(丝,self.丁,傆)}fn
乾(&self)->M{self.亥>=self.丑.亄||self.丑.乓.is_some_and(|t|乖::now()>=t)}fn 両(&mut self,丝:&I,丙:&[乺],伋:C)->C{self.亥+=1;self.佐(丝,丙,伋)}fn 佐(&self,丝:&I,丙:&[乺],伋:C)->C{let
l=self;if 丝.丟()==Some(乸::亖(l.丁)){return 以;}let 伌=l.伌(丝);if 丙.is_empty(){return l.丛(丝).saturating_add(伌);}let 伋=伋.saturating_sub(伌);let mut 佟=C::MAX;for
乚 in 丙{佟=佟.min(l.丛(&伶(丝,&乚.丆)));if 佟<=伋{break;}}佟.saturating_add(伌)}fn 伌(&self,丝:&I)->C{if self.亷.is_empty(){return 0;}儁(&self.亷,丝,self.丁)*偷/100}fn 丛(&self,j:&I)->C{let
伹=僁(j,self.丁);match&self.乎{Some(乎)if j.丟().is_none()=>伹+乎.佛(j,self.丁),_=>伹,}}fn 何(&self,争:&I,乀:&I)->P<傎>{{None}}fn 侾(&self,乢:&mut Vec<丹>){if let Some(乎)=&self.乎{for
僶 in&乎.伝{乢.push(丹::亻(僶.clone()));}}}#[allow(clippy::too_many_arguments)]fn 僵(&mut self,乀:&I,仨:C,乢:&[丹],乄:&[(C,F)],乪:&mut[M],丙:&[乺],仪:&mut 仟,侄:M,)->(P<(F,I,C)>,M){let
mut 下=None;let mut 伺=仨;for&(佌,三)in 乄{if 乪[三]{continue;}if 侄&&佌!=C::MAX&&佌<=伺-仨{return(下,true);}if self.乾(){return(下,false);}乪[三]=true;let 丆=乢[三].丆();let
mut 丅=乀.clone();if!佱(&mut 丅,丆)||self.俆(&丅){仪.insert(乻(丆),C::MIN/4);continue;}let 両=self.両(&丅,丙,伺);仪.insert(乻(丆),両-仨);if 両>伺{伺=両;下=Some((三,丅,両));}}(下,false)}fn
似(&mut self,争:&I,丙:&[乺],伉:&[Z],傪:M)->亭{let l=self;let mut first=None;let mut 乀=争.clone();let mut 丆=K::new();let mut 仨=l.両(&乀,丙,C::MIN);let mut 仪=仟::default();let
mut 乢=K::new();let mut 乄=K::new();while 乀.丟().is_none()&&!l.乾(){if 丆.is_empty()&&傪{match&l.仉{Some(仉)=>乢.clone_from(仉),None=>{俦(&乀,&mut 乢);if let Some(乎)=l.乎.as_ref().filter(|g|g.僭){乢.push(丹::亻(乎.与.clone()));}l.侾(&mut
乢);l.仉=Some(乢.clone());}}}else{俦(&乀,&mut 乢);l.侾(&mut 乢);}傦(&乀,丙,&mut 乢);let 何=l.何(争,&乀);乄.clear();for(三,亗)in 乢.iter().enumerate(){let k=乻(亗.丆());let 佌=仪.get(&k).or(l.们.get(&k)).copied();乄.push((佌.unwrap_or(C::MAX),三));}let
mut 侎=false;if!侎{乄.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乪=vec![false;乢.len()];if 丆.is_empty(){for(三,亗)in 乢.iter().enumerate(){乪[三]=伉.contains(&乻(亗.丆()));}}let
mut 下=None;for 侄 in[true,false]{let(乍,儐)=l.僵(&乀,仨,&乢,&乄,&mut 乪,丙,&mut 仪,侄,);下=乍;if 下.is_some()||!儐{break;}}let Some((三,丅,両))=下 else{break;};if 丆.is_empty(){first=Some(乻(乢[三].丆()));}丆.extend_from_slice(乢[三].丆());乀=丅;仨=両;}for(k,亨)in
仪{let 俪=l.们.entry(k).or_insert(亨);*俪=(*俪).max(亨);}亭{丆,丝:乀,first,丐:None,}}fn 仈(&self,丝:&I)->K<K<L>>{let mut 丅=丝.clone();丅.休();let mut 万=K::new();if 丅.丟().is_some(){return
万;}let 乽=丅.丣();let 丌=丅.丌(乽);if let Some(乊)=佶(&丅,T[self.丁],丌){万.push(乊.丆);}for 丳 in 俚(&丅,侤+偺,丌,偹){万.push(丳.丆);}let mut 俧=K::new();僎(&丅,&mut 俧);万.push(俧);let
mut 严=仢{丁:乽,乽:true,丑:乐{亄:偻,..self.丑},亥:0,们:仟::default(),仉:None,佖:false,乎:None,仩:(0,0),亷:K::new(),};万.push(严.似(&丅,&[],&[],true).丆);万.retain(|丆|!丆.is_empty());万}fn
俀(&self,丝:&I)->K<乺>{self.仈(丝).into_iter().map(|丆|{let 伎=self.丛(&伶(丝,&丆));乺{丆,伎}}).collect()}fn 亦(&mut self,争:&I,亗:&丹,丙:&[乺])->P<亭>{let mut 个=争.clone();if!佱(&mut
个,亗.丆())||self.俆(&个){return None;}self.亥+=1;let 乮=self.似(&个,丙,&[],false);let mut 丆=亗.丆().to_vec();丆.extend_from_slice(&乮.丆);Some(亭{丆,丝:乮.丝,first:Some(乻(亗.丆())),丐:None,})}fn
伔(&self,与:&亭,丙:&[乺])->C{let 両=self.佐(&与.丝,丙,C::MIN);match&与.丐{Some(丐)if!丐.is_empty()=>両.min(self.佐(&与.丝,丐,C::MIN)),_=>両,}}}impl 仢{fn 傶(&mut self,两:&[亭],乯:&[P<C>],丙:&[乺],(书,乿):(P<F>,F),丑:乐,举:&mut
乹,)->P<F>{let 书=书?;let 儈=|三:F|乯[三].unwrap_or(C::MIN);let mut 乄:K<F> =(0..两.len()).collect();乄.sort_by_key(|&三|伂(儈(三)));let mut 亂:K<F> =乄.into_iter().take(乿).collect();if!亂.contains(&书){亂.push(书);}let
mut 亙:K<K<I>> =K::new();for&三 in&亂{let 与=&两[三];let mut 候=K::new();if 与.丝.丟().is_none(){let mut 乏:K<&[L]> =K::new();let 丐=与.丐.iter().flatten();for 乚 in
丙.iter().chain(丐){if!乏.contains(&乚.丆.as_slice()){乏.push(&乚.丆);候.push(伶(&与.丝,&乚.丆));}}}亙.push(候);}let 乱:F=亙.iter().map(K::len).sum();self.仩=(亂.len(),乱);let
mut 乫=乱;let mut 下:P<(C,M,F)> =None;for(也,&三)in 亂.iter().enumerate(){let mut 之=if 亙[也].is_empty(){self.伔(&两[三],丙)}else{C::MAX};for 他 in&亙[也]{let 丛=self.僙(他,丑,乫,举);乫-=1;之=之.min(丛);}let
乻=(之,三==书,伂(也));let 佳=下.is_none_or(|(d,t,r)|乻>(d,t,伂(r)));if 佳{下=Some((之,三==书,也));}}下.map(|(_,_,也)|亂[也])}fn 僙(&self,j:&I,丑:乐,乫:F,举:&mut 乹,)->C{if j.丟().is_some(){return
self.丛(j);}let 事=乫.max(1);let 仲=match 丑.之{Some(之)=>{let 乼=乖::now();let 仜=之.saturating_duration_since(乼).div_f64(事 as 乨);乐{乓:Some(乼+仜.mul_f64(0.6)),中:Some(乼+仜),之:None,亄:Z::MAX,}}None=>乐{乓:None,中:None,之:None,亄:(丑.亄/事
as Z).max(1),},};let 並=侗(j,仲,举,None,(None,None));並.両.unwrap_or_else(||self.丛(j))}}fn 僛(丑:乐,事:Y)->乐{let 乼=乖::now();let 低=乨::from(事)/100.0;let 丳=|t:乖|乼+t.saturating_duration_since(乼).mul_f64(低);乐{乓:丑.乓.map(丳),中:丑.中.map(丳),之:None,亄:(企::from(丑.亄)*企::from(事)/100).max(1)as
Z,}}impl 仢{fn 僜(&self,两:&[亭],乯:&[P<C>],丙:&[乺],(书,乞):(P<F>,估),(产,举):(乐,&mut 乹),)->P<F>{let 书=书?;let 仴=Duration::from_secs_f64(停/1e6*佝().min(100.0),);let
产=乐{中:产.中.map(|中|中.checked_sub(仴).unwrap_or(中)),..产};let 亃=if 乞.他==亁::伭{亁::伭}else{亁::令};let mut 乄:K<F> =(0..两.len()).filter(|&三|三!=书&&乯[三].is_some()).collect();乄.sort_by_key(|&三|伂(乯[三]));let
亂:K<F> =std::iter::once(书).chain(乄).take(乞.亂.max(1)).collect();let mut 亙:K<K<I>> =K::new();for&三 in&亂{let 与=&两[三];let mut 享:K<(C,I)> =K::new();if 与.丝.丟().is_none(){let
mut 乏:K<&[L]> =K::new();let 丐=与.丐.iter().flatten();for 乚 in 丙.iter().chain(丐){if!乏.contains(&乚.丆.as_slice()){乏.push(&乚.丆);let 个=伶(&与.丝,&乚.丆);享.push((self.丛(&个),个));}}}享.sort_by_key(|(伎,_)|*伎);享.truncate(乞.仈.max(1));亙.push(享.into_iter().map(|(_,个)|个).collect());}let
乱:F=亙.iter().map(K::len).sum();let 儮=if 乞.丼{企::from(产.亄)*偂/100}else{企::from(产.亄)*企::from(100-乞.事.min(100))/100};let 僤=Duration::from_secs_f64(偫/1e6*佝().min(100.0),);let
傾=(儮/乱.max(1)as 企).max(1)as Z;let mut 乫=乱;let mut 下:P<(C,M,F)> =None;for(也,&三)in 亂.iter().enumerate(){let mut 之=if 亙[也].is_empty(){self.伔(&两[三],丙)}else{C::MAX};let
俣=|乫:F|match 产.中{Some(中)if 乞.丼=>{中.saturating_duration_since(乖::now()).div_f64(乫.max(1)as 乨)>=僤}_=>true,};let mut 亃=亃;let mut 俏=true;if 乞.丼&&亃==亁::令&&!亙[也].is_empty()&&!俣(乫){if
乞.他==亁::侫{亃=亁::伭;}else if 也==0{return None;}else{乫-=亙[也].len();continue;}}for 他 in&亙[也]{if 产.中.is_some_and(|中|乖::now()>=中){return 下.map(|(_,_,也)|亂[也]);}if
亃==亁::令&&!俣(乫){俏=false;乫-=1;continue;}let mut 仲=乐{乓:None,中:None,之:None,亄:傾,};if let Some(中)=产.中{let 乼=乖::now();let 仜=中.saturating_duration_since(乼).div_f64(乫.max(1)as
乨);let 乓=if 亃==亁::令{0.6}else{0.9};仲.乓=Some(乼+仜.mul_f64(乓));仲.中=Some(乼+仜);仲.亄=Z::MAX;}let 丛=self.僚(他,亃,仲,举);乫-=1;之=之.min(丛);}if!俏{if 也==0{return None;}continue;}let
乻=(之,三==书,伂(也));let 佳=下.is_none_or(|(d,t,r)|乻>(d,t,伂(r)));if 佳{下=Some((之,三==书,也));}}下.map(|(_,_,也)|亂[也])}fn 僚(&self,j:&I,亃:亁,丑:乐,举:&mut 乹)->C{if j.丟().is_some(){return
self.丛(j);}match 亃{亁::令=>{let 並=侗(j,丑,举,None,(None,None));並.両.unwrap_or_else(||self.丛(j))}亁::伭|亁::侫=>{if 仃(j).is_some(){return 以;}let mut 临=仢{丁:self.丁,乽:false,丑,亥:0,们:仟::default(),仉:None,佖:倜(j),乎:None,仩:(0,0),亷:K::new(),};let
与=临.似(j,&[],&[],true);临.佐(&与.丝,&[],C::MIN)}}}}fn 俰(两:&[亭],丝:&I)->P<K<乺>>{两.iter().find(|p|p.丐.is_some()&&p.丝.儇(丝)).and_then(|p|p.丐.clone())}fn 儀(乍:&[乺],丙:&mut
Vec<乺>)->M{let 么:K<_> =丙.iter().map(|r|r.丆.clone()).collect();for 乚 in 乍{if 丙.iter().any(|r|r.丆==乚.丆){continue;}丙.push(乚.clone());}丙.sort_by_key(|乚|乚.伎);丙.truncate(偦);丙.iter().map(|r|&r.丆).ne(&么)}fn
侖(j:&I,丑:乐,举:&mut 乹)->伳{倡(j,丑,举,None)}fn 倡(j:&I,丑:乐,举:&mut 乹,乎:P<伃>,)->伳{let 倩=僖(j.乁());let 乾=(倽!=0&&信(j.乁())&&仃(j).is_none()).then(||儕(j)).filter(|(_,丩)|!丩.is_empty());let
乔=乾.as_ref().map_or(j,|(个,_)|个);let 倏=(傂!=0&&信(j.乁())&&仃(乔).is_none()).then(||儊(乔)).filter(|(_,丄)|!丄.is_empty());let 乔=倏.as_ref().map_or(乔,|(个,_)|个);let
修=(倩&&偖!=0&&仃(乔).is_none()).then(||僗(乔)).filter(|(_,丩)|!丩.is_empty());let 伹=修.as_ref().map_or(乔,|(个,_)|个);let mut 並=侗(伹,丑,举,乎,(侧,偛));if let Some((_,丩))=修{並.丆.splice(0..0,丩);}if
let Some((_,丄))=倏{並.丆.splice(0..0,丄);}if let Some((_,丩))=乾{並.丆.splice(0..0,丩);}if 倩&&false{並.丆=儩(j,&並.丆);}並}fn 侗(j:&I,丑:乐,举:&mut 乹,乎:P<伃>,(之,乞):(P<F>,P<估>),)->伳{let
丁=j.丣();let mut 並=伳::default();if j.丟().is_some(){return 並;}if let Some(丆)=仃(j){並.丆=丆;並.両=Some(以);return 並;}let 丵=|事:乨|match(丑.乓,丑.中){(Some(乓),Some(中))=>Some(乓+(中-乓).mul_f64(事)),_=>None,};if
偋.is_some_and(|丏|j.乁()>=丏){举.丝();}if 举.價(j){let 丆=举.丏(j,丵(0.4));let 傩=丆.iter().any(|丒|{matches!(丒,L::亇{..}|L::亢{..}|L::于{..})});let 亲=偉&&!傩&&j.乁()>=偊&&j.丌(丁)>=偈;if!亲{並.举=true;並.丆=丆;return
並;}举.丝();}let 产=丑;let 丑=乞.filter(|乞|!乞.丼).map_or(丑,|乞|僛(丑,乞.事));let 丵=|事:乨|match(丑.乓,丑.中){(Some(乓),Some(中))=>Some(乓+(中-乓).mul_f64(事)),_=>None,};let mut
临=仢{丁,乽:false,丑:乐{乓:丵(倶),..丑},亥:0,们:仟::default(),仉:None,佖:倜(j),乎,仩:(0,0),亷:{亷(j,丁)},};let mut 丙=K::new();let mut 两:K<亭> =K::new();let mut 伉=K::new();let
mut 佁=false;let mut 亦:K<丹> =K::new();let mut 乔=临.乎.as_ref().filter(|g|g.乔).map(|g|丹::亻(g.与.clone()));while 並.佹<偟&&(两.is_empty()||!临.乾()){let 侔=match 乔.take(){Some(亗)=>临.亦(j,&亗,&丙),None=>None,};let
与=if let Some(与)=侔{与}else if 佁{let Some(亗)=亦.pop()else{break;};match 临.亦(j,&亗,&丙){Some(与)=>与,None=>continue,}}else{临.似(j,&丙,&伉,true)};並.佹+=1;let 倎=两.iter().any(|p|p.丆==与.丆);let
first=与.first;let 倚=临.乾();let mut 与=与;let mut 俸=false;if!倚&&!倎{let 乍=俰(&两,&与.丝).unwrap_or_else(||临.俀(&与.丝));俸=儀(&乍,&mut 丙);与.丐=Some(乍);}if!倎{两.push(与);}if
倚{break;}if!俸&&!佁{match first{Some(first)=>伉.push(first),None=>{佁=true;亦=临.仉.clone().unwrap_or_default();亦.retain(|a|!伉.contains(&乻(a.丆())));let 何=临.何(j,j);let
亨=|a:&丹|{临.们.get(&乻(a.丆())).copied().unwrap_or(C::MIN)};let mut 侎=false;if!侎{亦.sort_by_key(亨);}}}}}let 僀=!临.乾();並.亦=F::from(佁);並.亥=临.亥;並.丙=丙.len();並.两=两.len();let
俱=||丑.中.is_some_and(|t|乖::now()>=t);let mut 乯:K<P<C>> =vec![None;两.len()];for 三 in(0..两.len()).rev(){if 三+1<两.len()&&俱(){break;}乯[三]=Some(临.伔(&两[三],&丙));}let
仙=|乯:&[P<C>]|{let mut 下:P<(C,F)> =None;for(三,両)in 乯.iter().enumerate().rev(){if let Some(両)=*両{if 下.is_none_or(|(亠,_)|両>亠){下=Some((両,三));}}}下};let mut
下=仙(&乯);临.丑.乓=丑.中;while let Some((_,三))=下{if 两[三].丐.is_some()||俱(){break;}let 乍=俰(&两,&两[三].丝).unwrap_or_else(||临.俀(&两[三].丝));两[三].丐=Some(乍);並.俍+=1;乯[三]=Some(临.伔(&两[三],&丙));下=仙(&乯);}if
let Some(乞)=乞.filter(|乞|!乞.丼||僀){let 书=下.map(|(_,三)|三);let 傭=临.僜(&两,&乯,&丙,(书,乞),(产,举));if let Some(三)=傭{下=Some((乯[三].unwrap_or(C::MIN),三));}}else if let
Some(乿)=之{let 侔=乖::now();for(三,両)in 乯.iter_mut().enumerate(){両.get_or_insert_with(||临.伔(&两[三],&丙));}下=仙(&乯);let 书=下.map(|(_,三)|三);let 佻=临.傶(&两,&乯,&丙,(书,乿),丑,举);if
let Some(三)=佻{下=Some((乯[三].unwrap_or(C::MIN),三));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乁(),临.仩.0,临.仩.1,J::from(佻.is_some()&&佻!=书),侔.elapsed().as_secs_f64()*1000.0);}並.両=下.map(|(両,_)|両);if
let Some((_,三))=下{並.倛=临.乎.as_ref().is_some_and(|g|!g.与.is_empty()&&两[三].丆.starts_with(&g.与));並.伝=临.乎.as_ref().map_or(0,|g|{g.伝.iter().filter(|p|p.iter().all(|c|两[三].丆.contains(c))).count()});let
mut 乒=j.clone();for&丒 in&两[三].丆{if 乒.乇(丒){並.丆.push(丒);}}}並}fn 僸(丑:&dyn Fn(乖,Y)->乐,mut 举:乹,侃:impl BufRead,位:impl Write,)->Result<(),乜>{let mut 儅=侲::default();习(侃,位,|仮,亓,丏,乔|match
I::read(仮,亓,亣::佢,丏){Ok(j)=>{let 仱=乎(&j,&mut 儅);let 並=match 仱{Some(乎)=>{倡(&j,丑(乔,丏),&mut 举,Some(乎))}None=>侖(&j,丑(乔,丏),&mut 举),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丏,並.佹,並.亥,並.丙,並.俍,並.亦,J::from(並.倛),並.伝,乔.elapsed());傟(&並.丆)}Err(仔)=>{eprintln!("plan: cannot read the input: {}"
,仔);"WAIT".to_string()}},)}#[derive(Default)]struct 侲{允:BTreeMap<Y,F>,}struct 伃{与:K<L>,僭:M,乔:M,伝:K<K<L>>,僬:K<(F,C,C)>,倆:C,}impl 伃{fn 佛(&self,j:&I,一:F)->C{if
self.倆==0{return 0;}let(丷,严)=(j.丂(一),j.丂(1-一));let mut 乱=0;for&(q,丛,伙)in&self.僬{乱+=if 丷.上(q){丛}else if 严.上(q){-丛}else{伙};}self.倆*乱/4}}fn 乎(j:&I,丙:&mut
侲)->P<伃>{let 乼=j.乁();{return None;}}const 偗:F=8;enum 倴{儾,}struct 傕{一:F,d:[J;O],亳:G,佃:G,乵:倴,兀:M,丌:C,}const 倲:乨=45.0;const 偁:乨=800.0;const 侸:乨=1.0;const
傁:乨=0.6;fn 丑(乔:乖,丏:Y)->乐{if let Some(亄)=儽("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乐{乓:None,中:None,之:None,亄,};}let
侖=if 丏==1{侸.min(10.0)}else{侸};let 仺=(佝()*侖).min(100.0);let 僩=if 丏==1{偁}else{倲};let 丯=Duration::from_secs_f64(僩/1000.0*仺);let 之=侧.map(|_|{let 仺=佝().min(100.0);乔+Duration::from_secs_f64(倸/1000.0*仺)});乐{乓:Some(乔+丯.mul_f64(傁)),中:Some(乔+丯),之,亄:Z::MAX,}}const
偳:F=9;const 偭:亼=亼{且:3,丢:1,丌:1,丳:2,亳:2,伥:2,丱:6,仞:1,九:0,佲:false,乄:側,};const 偸:Y=0;const 側:了=了::佥{亮:8};const 偲:J=J::MAX;const 偯:C=2;const 傑:仐=仐::侣;const 偰:C=18;const
偮:C=0;const 偱:F=32;fn 举()->乹{僲(偱)}fn 僲(乿:F)->乹{let 亞=亽::代{习:偳,乿,丸:偭,佑:偸,};let 丮=偾.iter().map(|&乙|丬{佒:偲,亰:偯,佅:偰,伵:偮,..乙}).collect();乹::丽(亞,丮,丬::伴).儻(傑)}fn
main(){let 儗=io::stdin();let 儘=io::stdout();if let Err(仔)=僸(&丑,举(),儗.lock(),儘.lock()){eprintln!("plan: {}",仔);std::process::exit(1);}}const 傒:&str="CG_TIME_SCALE";fn
佝()->乨{僴(儽(傒).ok().as_deref())}fn 僴(丛:P<&str>)->乨{丛.and_then(|亓|亓.trim().parse::<乨>().ok()).filter(|仺|仺.is_finite()&&*仺>0.0).unwrap_or(1.0)}const _:()=assert!(偀==16);const
偀:F=16;const 倵:乨=0.4;const 偧:J=4;#[derive(Clone,Copy)]struct 伇{九:G,俌:G,伖:G,}impl 伇{fn 会(j:&I)->伇{let(a,伍)=倁(j,T[0]);let(b,佀)=倁(j,T[1]);let 乱=a[T[1]];let
僝=伍[T[1]];let mut 乛=伇{九:G::Q,俌:G::Q,伖:G::Q,};for q in j.map().丕.iter(){if 伍[q]==J::MAX||佀[q]==J::MAX{continue;}if 伍[q].abs_diff(佀[q])<=1{乛.俌.丧(q);}if 伍[q].abs_diff(佀[q])<=偧{乛.伖.丧(q);}let
僮=伩::from(伍[q])+伩::from(佀[q])==伩::from(僝);if 乱>0.0&&僮&&q!=T[0]&&q!=T[1]&&a[q]*b[q]/乱>=倵{乛.九.丧(q);}}乛}fn 佊(&self)->G{self.九&self.伖}}fn 儚(j:&I,儓:G)->[J;O]{let
丕=j.map().丕;let mut 万=[J::MAX;O];let mut 互=儓&丕;let mut 仱=互;let mut 业=0u8;while!仱.is_empty(){for q in 仱.iter(){万[q]=业;}let 丅=(仱.专()&丕).丘(互);互|=丅;仱=丅;业=业.saturating_add(1);}万}fn
倁(j:&I,不:F)->([乨;O],[J;O]){let 乑=儚(j,G::q(不));let mut 乄:K<F> =j.map().丕.iter().filter(|&c|乑[c]!=J::MAX).collect();乄.sort_by_key(|&c|乑[c]);let mut 东=[0.0;O];东[不]=1.0;for
q in 乄{if q==不{continue;}let 乣=G::q(q).专()&j.map().丕;东[q]=乣.iter().filter(|&n|乑[n]!=J::MAX&&乑[n]+1==乑[q]).map(|n|东[n]).sum();}(东,乑)}const U:F=12;const
O:F=U*U;const 亏:F=4*U;const 交:Z=(1<<亏)-1;const 伫:Z=1|1<<12|1<<24|1<<36;const 佣:Z=伫<<11;const 侵:Z=(1<<U)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Z;3]);impl
G{const Q:G=G([0;3]);const 倮:G=G([交;3]);#[inline]fn q(q:F)->G{let mut 义=G::Q;义.丧(q);义}#[inline]fn 上(self,q:F)->M{(self.0[q/亏]>>(q%亏))&1!=0}#[inline]fn
丧(&mut self,q:F){self.0[q/亏]|=1<<(q%亏);}#[inline]fn clear(&mut self,q:F){self.0[q/亏]&=!(1<<(q%亏));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
伦(self)->[Z;3]{self.0}#[inline]fn count(self)->Y{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 丘(self,丞:G)->G{G([self.0[0]&!丞.0[0],self.0[1]&!丞.0[1],self.0[2]&!丞.0[2],])}#[inline]fn
iter(self)->佡{佡{來:self.0,丵:0,}}#[inline]fn 佔(self)->G{let[a,b,c]=self.0;G([(a>>U)|((b&侵)<<(亏-U)),(b>>U)|((c&侵)<<(亏-U)),c>>U,])}#[inline]fn 体(self)->G{let[a,b,c]=self.0;G([(a<<U)&交,((b<<U)&交)|(a>>(亏-U)),((c<<U)&交)|(b>>(亏-U)),])}#[inline]fn
們(self)->G{let[a,b,c]=self.0;G([(a>>1)&!佣&交,(b>>1)&!佣&交,(c>>1)&!佣&交,])}#[inline]fn 倒(self)->G{let[a,b,c]=self.0;G([(a<<1)&!伫&交,(b<<1)&!伫&交,(c<<1)&!伫&交,])}#[inline]fn
专(self)->G{let l=self;l.佔()|l.体()|l.們()|l.倒()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丞:G)->G{G([self.0[0]&丞.0[0],self.0[1]&丞.0[1],self.0[2]&丞.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丞:G)->G{G([self.0[0]|丞.0[0],self.0[1]|丞.0[1],self.0[2]|丞.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丞:G){*self=*self|丞;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::倮.丘(self)}}struct 佡{來:[Z;3],丵:F,}impl Iterator for 佡{type Item=F;#[inline]fn
next(&mut self)->P<F>{let l=self;while l.丵<3{let 佉=l.來[l.丵];if 佉!=0{l.來[l.丵]=佉&(佉-1);return Some(l.丵*亏+佉.trailing_zeros()as F);}l.丵+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{五{丠:Y,x:J,y:J},亇{七:J,x:J,y:J},亢{x:J,y:J},于{x:J,y:J},}impl L{fn 儧(&self)->乜{match*self{L::五{丠,x,y}=>format!("MOVE {} {x} {y}",丠),L::亇{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亢{x,y}=>format!("BUILD MINE {x} {y}"),L::于{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
傟(丆:&[L])->乜{if 丆.is_empty(){return "WAIT".to_string();}let mut 为=乜::with_capacity(16*丆.len());for(三,丒)in 丆.iter().enumerate(){if 三>0{为.push(';');}为.push_str(&丒.儧());}为}#[derive(Clone,Copy,PartialEq,Default)]enum
亣{侻,儿,傜,#[default]佢,}impl 亣{fn 亚(self)->J{match self{亣::侻=>1,_=>3,}}fn 伷(self)->M{matches!(self,亣::傜|亣::佢)}fn 伈(self)->M{self==亣::佢}}const 井:J=J::MAX;struct
京{乧:G,丕:G,丨:G,乌:Box<[J]>,专:[[[J;4];O];2],}thread_local!{static 做:RefCell<P<Arc<京>>> =const{RefCell::new(None)};}impl 京{fn 儏(乧:G,丨:G)->Arc<京>{做.with(|亴|{let
mut 亴=亴.borrow_mut();if let Some(仳)=亴.as_ref(){if 仳.乧==乧&&仳.丨==丨{return Arc::clone(仳);}}let 仳=Arc::new(京::伻(乧,丨));*亴=Some(Arc::clone(&仳));仳})}fn 伻(乧:G,丨:G)->京{let
丕=!乧;const 傃:[[(伨,伨);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 专=[[[井;4];O];2];for(一,主)in 傃.iter().enumerate(){for q in
丕.iter(){let(x,y)=((q%U)as 伨,(q/U)as 伨);let mut 东=0;for&(傺,傻)in 主{let(俺,俻)=(x+傺,y+傻);if(0..U as 伨).contains(&俺)&&(0..U as 伨).contains(&俻){let 丅=俻 as F*U+俺
as F;if 丕.上(丅){专[一][q][东]=丅 as J;东+=1;}}}}}let mut 乌=vec![井;O*O].into_boxed_slice();let mut 侍=[0u8;O];for 不 in 丕.iter(){let 今=&mut 乌[不*O..(不+1)*O];今[不]=0;侍[0]=不
as J;let(mut 侀,mut 侕)=(0,1);while 侀<侕{let q=侍[侀]as F;侀+=1;for&丅 in&专[0][q]{if 丅!=井&&今[丅 as F]==井{今[丅 as F]=今[q]+1;侍[侕]=丅;侕+=1;}}}}京{乧,丕,丨,乌,专,}}#[inline]fn
乌(&self,不:F,乕:F)->J{self.乌[不*O+乕]}}const 健:Y=100;const 亡:C=15;const 傗:[C;3]=[1,4,20];const T:[F;2]=[0,O-1];#[derive(Clone,Copy,PartialEq)]enum 乸{亖(F),侩,}#[derive(PartialEq)]enum
亀{佫,佪,伱,}#[derive(Clone)]struct I{map:Arc<京>,丶:亣,丐:[G;2],丂:[G;2],丷:G,乲:G,丄:[G;2],七:[G;3],亪:G,从:[Y;O],丌:[C;2],丢:[C;2],丣:F,乁:Y,仅:Y,丟:P<乸>,仗:M,}impl I{fn
儇(&self,丞:&I)->M{let l=self;Arc::ptr_eq(&l.map,&丞.map)&&l.丶==丞.丶&&l.丐==丞.丐&&l.丂==丞.丂&&l.丷==丞.丷&&l.乲==丞.乲&&l.丄==丞.丄&&l.七==丞.七&&l.亪==丞.亪&&l.从==丞.从&&l.丌==丞.丌&&l.丢==丞.丢&&l.丣==丞.丣&&l.乁==丞.乁&&l.仅==丞.仅&&l.丟==丞.丟}}fn
俨(mut 乭:G,丐:G)->G{loop{let 丅=(乭|乭.专())&丐;if 丅==乭{return 乭;}乭=丅;}}fn 亐(丐:G,仭:F)->G{if!丐.上(仭){return G::Q;}let mut 乭=G::q(仭);loop{let 丅=(乭|乭.专())&丐;if 丅==乭{return
乭;}乭=丅;}}impl I{fn 丣(&self)->F{self.丣}fn 乁(&self)->Y{self.乁}fn 丟(&self)->P<乸>{self.丟}fn 丶(&self)->亣{self.丶}fn 件(&self,一:F)->C{let l=self;let 丄=l.丄[一];l.丌[一]+10*C::from((丄&l.七[0]).count())+20*C::from((丄&l.七[1]).count())+30*C::from((丄&l.七[2]).count())}fn
丌(&self,一:F)->C{self.丌[一]}fn 丢(&self,一:F)->C{self.丢[一]}fn 侜(&self,一:F)->F{self.丄[一].count()as F}fn map(&self)->&京{&self.map}fn 丗(&self,一:F)->G{self.丐[一]}fn
丂(&self,一:F)->G{self.丂[一]}fn 丄(&self,一:F)->G{self.丄[一]}fn 仍(&self,q:F)->P<(Y,J)>{let l=self;(l.丄[0]|l.丄[1]).上(q).then(||(l.从[q],l.侅(q)))}fn 些(&self)->G{self.丄[self.丣]&self.亪}fn
丩(&self)->G{self.丷}fn 乳(&self)->G{self.乲}fn 儰(&self,q:F)->P<J>{(q<O&&(self.丄[0]|self.丄[1]).上(q)).then(||self.侅(q))}fn 仝(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
儖(&mut self,一:F){let l=self;if l.仗{debug_assert_eq!(l.丂,[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])]);}else{l.丂=[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])];l.仗=true;}let 傳=l.丄[一].丘(l.丂[一]);l.侐(傳);l.俑();l.丌[一]+=l.丢[一];if
l.丌[一]<0{l.丌[一]=0;l.侐(l.丄[一]);}l.亪|=l.丄[一];}fn 俑(&mut self){for 一 in 0..2{self.俐(一);}}fn 俐(&mut self,一:F){let l=self;let 丂=l.丂[一];let 丄=丂&l.丄[一];let mut
丢=C::from(丂.count())+4*C::from((丂&l.丷).count());for(七,儲)in 傗.iter().enumerate(){丢-=儲*C::from((丄&l.七[七]).count());}l.丢[一]=丢;}fn 休(&mut self){let l=self;if
l.丟.is_some(){return;}if l.丣==1{if l.乁>=健{l.丟=Some(match l.件(0).cmp(&l.件(1)){侟=>乸::亖(0),侠=>乸::亖(1),侞=>乸::侩,});return;}l.乁+=1;}l.丣=1-l.丣;l.儖(l.丣);}fn 侌(&mut
self,丆:&[L]){let l=self;if l.丟.is_some(){return;}let 佽=l.仅;for&丒 in 丆{if l.傹(丒,佽){continue;}l.乇(丒);if l.丟.is_some(){return;}}l.休();}fn 傹(&self,丒:L,佽:Y)->M{let
l=self;match 丒{L::五{丠,x,y}=>{l.仧(x,y).is_none()||丠>=佽||l.俢(l.丣,丠).is_none()}L::亇{七,x,y}=>{l.仧(x,y).is_none()||七==0||七>l.丶.亚()}L::亢{x,y}|L::于{x,y}=>{l.仧(x,y).is_none()}}}#[inline]fn
仧(&self,x:J,y:J)->P<F>{let(x,y)=(F::from(x),F::from(y));(x<U&&y<U&&!self.map.乧.上(y*U+x)).then_some(y*U+x)}fn 俢(&self,一:F,丠:Y)->P<F>{self.丄[一].iter().find(|&q|self.从[q]==丠)}#[inline]fn
侅(&self,q:F)->J{if self.七[0].上(q){1}else if self.七[1].上(q){2}else{3}}fn 傥(&self,乽:F)->G{let 乳=self.乲&self.丐[乽];let 丂=self.丂[乽];乳|(丂&(丂&乳).专())}fn 乗(&self,一:F,七:J)->G{let
l=self;debug_assert!((1..=3).contains(&七));let 乽=1-一;let 丄=l.丄[0]|l.丄[1];let 傿=l.仓();let 儯=match 七{1 if l.丶==亣::侻=>l.七[1]|l.七[2],1=>丄,2=>l.七[1]|l.七[2],_=>G::Q,};let
乗=傿|l.丐[乽].丘(儯);if 七<3{乗.丘(l.傥(乽))}else{乗}}fn 付(&self,一:F)->G{self.丂[一]|self.丂[一].专()}fn 仓(&self)->G{let l=self;let 丄=l.丄[0]|l.丄[1];let 僔=G::q(T[0])|G::q(T[1]);l.map.丕.丘(丄|l.丷|l.乲|僔)}fn
乇(&mut self,丒:L)->M{let l=self;if l.丟.is_some(){return false;}let 一=l.丣;let 什=match 丒{L::亇{七,x,y}=>l.優(一,七,x,y),L::五{丠,x,y}=>l.僧(一,丠,x,y),L::亢{x,y}=>l.伻(一,true,x,y),L::于{x,y}=>l.伻(一,false,x,y),};let
Some(什)=什 else{return false;};match 什{亀::佫=>{}亀::佪 if l.仗=>{l.丂[一]=俨(l.丂[一],l.丐[一]);}亀::伱 if l.仗=>{l.丂[一]=俨(l.丂[一],l.丐[一]);l.丂[1-一]=亐(l.丐[1-一],T[1-一]);}亀::佪=>l.丂[一]=亐(l.丐[一],T[一]),亀::伱=>{l.丂=[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])];}}debug_assert!(!l.仗||l.丂==[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])]);if
什==亀::伱{l.俑();}else{l.俐(一);}if!l.丐[0].上(T[0]){l.丟=Some(乸::亖(1));}else if!l.丐[1].上(T[1]){l.丟=Some(乸::亖(0));}true}fn 侐(&mut self,且:G){let l=self;l.丄[0]=l.丄[0].丘(且);l.丄[1]=l.丄[1].丘(且);for
七 in&mut l.七{*七=七.丘(且);}l.亪=l.亪.丘(且);}fn 借(&mut self,一:F,q:F)->亀{let l=self;l.侐(G::q(q));l.丷.clear(q);l.乲.clear(q);let 乽=1-一;if l.丐[乽].上(q){l.丐[乽].clear(q);l.丐[一].丧(q);亀::伱}else
if l.丐[一].上(q){亀::佫}else{l.丐[一].丧(q);亀::佪}}fn 優(&mut self,一:F,七:J,x:J,y:J)->P<亀>{let l=self;if 七==0||七>l.丶.亚(){return None;}let q=l.仧(x,y)?;let 丈=10*C::from(七);if
l.丌[一]<丈||!l.付(一).上(q)||!l.乗(一,七).上(q){return None;}let 什=l.借(一,q);l.倂(一,七,q,l.仅);l.仅=l.仅.saturating_add(1);l.丌[一]-=丈;Some(什)}fn 倂(&mut self,一:F,七:J,q:F,丠:Y){self.丄[一].丧(q);self.七[F::from(七)-1].丧(q);self.从[q]=丠;}fn
僧(&mut self,一:F,丠:Y,x:J,y:J)->P<亀>{let l=self;let 世=l.仧(x,y)?;let 不=l.俢(一,丠)?;if!l.亪.上(不){return None;}let 七=l.侅(不);let 丰=l.乗(一,七);let 乣=l.map.专[一][不];if
乣.contains(&(世 as J))&&!丰.上(世){return None;}let mut 下=l.map.乌(不,世);let mut 伏=None;for&丅 in 乣.iter().take_while(|&&丅|丅!=井){let 丅=F::from(丅);let 乌=l.map.乌(丅,世);if
乌<下&&丰.上(丅){下=乌;伏=Some(丅);}}let 伏=伏?;let 什=l.借(一,伏);l.丄[一].clear(不);l.七[F::from(七)-1].clear(不);l.亪.clear(不);l.倂(一,七,伏,丠);Some(什)}fn 伻(&mut self,一:F,丷:M,x:J,y:J)->P<亀>{let
l=self;let 佯=if 丷{l.丶.伷()}else{l.丶.伈()};let q=l.仧(x,y)?;let 僯=l.map.丨.上(q);if!佯||l.丌[一]<亡||僯!=丷||!l.丐[一].上(q)||!l.付(一).上(q)||!l.仓().上(q){return None;}if
丷{l.丷.丧(q);}else{l.乲.丧(q);}l.丌[一]-=亡;Some(亀::佫)}}const 偡:C=1000000000;const 佦:C=0;const 偪:C=1;const 傓:C=2;impl I{fn read(仮:&str,丏:&str,丶:亣,乁:Y,)->Result<I,乜>{let
mut 丨=K::new();let mut 乂=仮.lines();let 东=佺(&mut 乂,"mine spot count")?;for _ in 0..东{let[x,y]=亵(价(&mut 乂,"a mine spot")?,"a mine spot")?;丨.push((伾(x)?,伾(y)?));}俞(乂,"the initial input")?;let
mut 乂=丏.lines();let mut 侁=[0i64;4];for(丛,乡)in 侁.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[例]=亵(价(&mut 乂,乡)?,乡)?;if 例.abs()>偡{return
Err(format!("{}: {} is out of range",乡,例));}*丛=例;}let mut 乧=G::Q;let mut 且=[G::Q;2];let mut 丂=[G::Q;2];for y in 0..U{let 今=价(&mut 乂,"a map row")?.trim();if
今.len()!=U{return Err(format!("map row {y} is not {} characters: {:?}",U,今));}for(x,伢)in 今.bytes().enumerate(){let q=y*U+x;match 伢{b'#'=>乧.丧(q),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
乷=F::from(伢==b'X'||伢==b'x');且[乷].丧(q);if 伢.is_ascii_uppercase(){丂[乷].丧(q);}}_=>{return Err(format!("map row {y} has {:?} at {x}",伢 as char))}}}}let 储=佺(&mut
乂,"building count")?;let mut 予=K::new();for _ in 0..储{let 亵=亵(价(&mut 乂,"a building")?,"a building")?;予.push(亵);}let 侜=佺(&mut 乂,"unit count")?;let mut 丄=K::new();for
_ in 0..侜{let 亵=亵(价(&mut 乂,"a unit")?,"a unit")?;丄.push(亵);}俞(乂,"the turn's input")?;let 俽=予.iter().find(|俇|俇[0]==0&&俇[1]==佦).ok_or("the bot's own HQ is not among the buildings")?;let
俬=併(俽[2],俽[3],乧)?;let 一=T.iter().position(|&仭|仭==俬).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",俬))?;let mut 倓=G::Q;for(x,y)in 丨{if
乧.上(y*U+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}倓.丧(y*U+x);}let 佭=|乷:F|if 乷==0{一}else{1-一};let mut j=I{map:京::儏(乧,倓),丶,丐:[G::Q;2],丂:[G::Q;2],丷:G::Q,乲:G::Q,丄:[G::Q;2],七:[G::Q;3],亪:G::Q,从:[0;O],丌:[0;2],丢:[0;2],丣:一,乁,仅:1,丟:None,仗:false,};for
乷 in 0..2{let 亝=佭(乷);j.丐[亝]=且[乷];j.丂[亝]=丂[乷];j.丌[亝]=侁[2*乷];j.丢[亝]=侁[2*乷+1];}let mut 俼=G::Q;for[亝,亃,x,y]in 予{let 乷=倈(亝)?;let q=併(x,y,乧)?;if!且[乷].上(q){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 俼.上(q){return Err(format!("two buildings at ({x}, {y})"));}俼.丧(q);match 亃{佦 if q==T[佭(乷)]=>{}佦=>{return
Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}偪=>j.丷.丧(q),傓=>j.乲.丧(q),_=>return Err(format!("unknown building type {}",亃)),}}let mut 乏=G::Q;let
mut 佈=0u32;for[亝,丠,七,x,y]in 丄{let 乷=倈(亝)?;let q=併(x,y,乧)?;if!且[乷].上(q){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if 乏.上(q){return
Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 丠=Y::try_from(丠).map_err(|_|format!("unit id {} is out of range",丠))?;if
乏.iter().any(|丞|j.从[丞]==丠){return Err(format!("two units have id {}",丠));}乏.丧(q);j.丄[佭(乷)].丧(q);j.七[七 as F-1].丧(q);j.从[q]=丠;佈=佈.max(丠);}if!乏.is_empty(){j.仅=佈.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佈))?;}j.亪=j.丄[一];j.仗=j.丂==[亐(j.丐[0],T[0]),亐(j.丐[1],T[1])];Ok(j)}}fn
价<'a>(乂:&mut Lines<'a>,乡:&str)->Result<&'a str,乜>{乂.next().ok_or_else(||format!("the text ends before {}",乡))}fn 俞(mut 乂:Lines<'_>,乡:&str)->Result<(),乜>{match
乂.find(|为|!为.trim().is_empty()){Some(为)=>Err(format!("extra text after the end of {}: {:?}",乡,为)),None=>Ok(()),}}fn 亵<const N:F>(为:&str,乡:&str)->Result<[C;N],乜>{let
mut 伦=为.split_whitespace();let mut 倦=[0i64;N];for 丛 in&mut 倦{let 仿=伦.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乡,为))?;*丛=仿.parse().map_err(|_|format!("{}: {:?} is not an integer",乡,仿))?;}if
伦.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乡,为));}Ok(倦)}fn 佺(乂:&mut Lines<'_>,乡:&str)->Result<F,乜>{let[东]=亵(价(乂,乡)?,乡)?;F::try_from(东).ok().filter(|&东|东<=O).ok_or_else(||format!("{}: {} is out of range",乡,东))}fn
伾(丛:C)->Result<F,乜>{F::try_from(丛).ok().filter(|&丛|丛<U).ok_or_else(||format!("coordinate {} is off the map",丛))}fn 併(x:C,y:C,乧:G)->Result<F,乜>{let q=伾(y)?*U+伾(x)?;if
乧.上(q){return Err(format!("({x}, {y}) is a void cell"));}Ok(q)}fn 倈(亝:C)->Result<F,乜>{match 亝{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亝)),}}const
偍:C=15;const 偬:C=6;const 侹:C=10;const 偽:J=3;const 傌:M=false;const 偒:C=0;const fn 但(一:F)->F{if 一==0{1}else{O-2}}const fn 侙(乶:M,q:F)->F{if 乶{O-1-q}else{q}}fn
儤(乶:M,且:G)->K<F>{let mut 万:K<F> =且.iter().collect();if 乶{万.reverse();}万}#[derive(Clone,Copy)]struct 丬{乃:C,伽:C,俔:J,侂:C,佅:C,俵:C,佒:J,俓:C,俒:C,伵:C,仫:C,任:C,乆:C,仯:C,仌:C,亰:C,余:M,佋:M,但:C,}impl
丬{const fn 乶(&self,一:F)->M{if 一==1{self.余}else{self.佋}}const 伴:丬=丬{乃:3,伽:2,俔:12,侂:4,佅:偍,俵:偬,佒:偽,俓:2,俒:2,伵:0,仫:0,任:0,乆:0,仯:0,仌:0,亰:0,余:傌,佋:false,但:偒,};const
fn 儺(self,仫:C,任:C,乆:C)->丬{丬{仫,任,乆,..self}}const fn 儹(self,仯:C,仌:C)->丬{丬{仯,仌,..self}}}fn 伧(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 乤(j:&I,不:G)->[J;O]{let mut
乑=[J::MAX;O];let 丕=j.map().丕;let mut 乘=不&丕;let mut 乏=乘;let mut d=0u8;while!乘.is_empty(){for q in 乘.iter(){乑[q]=d;}let 丅=(乘.专()&丕).丘(乏);乏|=丅;乘=丅;d=d.saturating_add(1);}乑}fn
僊(j:&I)->J{let 乑=乤(j,j.丗(0));j.丗(1).iter().map(|q|乑[q]).min().unwrap_or(J::MAX)}struct 亾<'a>{乙:&'a 丬,丁:F,严:[J;O],仼:[J;O],丼:G,买:G,丫:G,丨:G,丄:G,}impl 亾<'_>{fn
丽<'a>(j:&I,乙:&'a 丬)->亾<'a>{let 丁=j.丣();let 丷=乤(j,j.丗(丁));let 严=乤(j,j.丗(1-丁));let 仼=乤(j,G::q(T[1-丁]));let 丼=j.map().丕.丘(j.丗(0)|j.丗(1));let mut 买=G::Q;for
q in 丼.iter(){if 丷[q]<=严[q]{买.丧(q);}}亾{乙,丁,严,仼,丼,买,丫:j.丗(丁),丨:j.map().丨,丄:j.丄(丁),}}fn 丛(&self,q:F)->C{let l=self;let p=l.乙;let 乃=C::from((G::q(q).专()&l.丼).count());let
亮=p.俔;let 伽=C::from(亮)-C::from(l.严[q].min(亮));let 仭=if p.侂>0{C::from(l.仼[q].min(30))/p.侂}else{0};let 丐=C::from((G::q(q).专()&l.丫).count());let 为=if 丐<=1{p.任}else{0};let
乆=if l.丨.上(q){p.乆}else{0};let 乆=if q==但(l.丁)&&l.丨.上(q){乆+p.但}else{乆};let 佗=if 乃==0{p.仯}else{0};let 仌=p.仌*(22-C::from(l.仼[q].min(22)));let 亰=p.亰*C::from((G::q(q).专()&l.丄).count());p.乃*乃+p.伽*伽-仭+p.仫*丐-为+乆-佗+仌-亰}fn
下(&self,且:G)->P<F>{let 償=self.乙.乶(self.丁);且.iter().max_by_key(|&q|(self.丛(q),伂(侙(償,q))))}fn 佸(&mut self,q:F){let l=self;l.丼.clear(q);l.买.clear(q);l.丫.丧(q);l.丄.丧(q);}}fn
伞(j:&mut I,丒:L,万:&mut Vec<L>)->M{let 侼=j.乇(丒);if 侼{万.push(丒);}侼}fn 业(j:&mut I,不:F,乕:F,万:&mut Vec<L>)->M{let Some((丠,_))=j.仍(不)else{return false;};let(x,y)=伧(乕);伞(j,L::五{丠,x,y},万)}fn
儱(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-侹}#[derive(Clone,Copy)]enum 乴{伅,人{丩:J,丄:J},}fn 侚(j:&I,乙:&丬,亿:乴)->K<L>{let mut 乒=j.clone();let
mut 丏=亾::丽(j,乙);let mut 万=K::new();亜(&mut 乒,&mut 丏,&mut 万);match 亿{乴::伅=>僼(&mut 乒,&mut 丏,&mut 万),乴::人{丩,丄}=>{僅(&mut 乒,&mut 丏,丩,丄,&mut 万)}}万}fn 亜(j:&mut
I,丏:&mut 亾<'_>,万:&mut Vec<L>){let 丁=丏.丁;let mut 亲:K<F> =K::new();loop{let 丰=j.乗(丁,1);let mut 仙:P<(Y,F)> =None;for 不 in 儤(丏.乙.乶(丁),j.些()){if 亲.contains(&不){continue;}let
亶=(G::q(不).专()&丏.丼&丰).count();if 亶==0{亲.push(不);}else if 仙.is_none_or(|(n,_)|亶<n){仙=Some((亶,不));}}let Some((_,不))=仙 else{break;};丏.丄.clear(不);match 丏.下(G::q(不).专()&丏.丼&丰){Some(乕)if
业(j,不,乕,万)=>丏.佸(乕),_=>{丏.丄.丧(不);亲.push(不);}}}for 不 in 亲{if!j.些().上(不){continue;}let 世=[丏.买,丏.丼].into_iter().find_map(|且|{且.iter().min_by_key(|&q|{(j.map().乌(不,q),侙(丏.乙.乶(丁),q),)})});if
let Some(世)=世{业(j,不,世,万);}}}fn 僼(j:&mut I,丏:&mut 亾<'_>,万:&mut Vec<L>){let 丁=丏.丁;let p=丏.乙;let h=(p.佅-C::from(j.乁())).max(p.俵);let 儥=(C::from(僊(j))-p.俓).max(0)/p.俒.max(1)+p.伵;loop{let
丌=j.丌(丁);let 丄=j.侜(丁)as C;let 仜=C::from(丏.买.count());let q=丏.下(j.付(丁)&丏.丼&j.乗(丁,1));let 倥=儱(h,(仜/(丄+1)).min(儥));let 俋=q.is_some()&&丌>=侹&&倥>0;let 俶=4*h-亡;let
乆=俷(j,丏);let 傫=乆.is_some()&&丌>=亡&&俶>0;if 傫&&(!俋||俶>=倥){let(x,y)=伧(乆.unwrap_or_default());if 伞(j,L::亢{x,y},万){continue;}break;}let Some(q)=q.filter(|_|俋)else{break;};let(x,y)=伧(q);if!伞(j,L::亇{七:1,x,y},万){break;}丏.佸(q);}}fn
俷(j:&I,丏:&亾<'_>)->P<F>{let 丁=丏.丁;(j.map().丨&j.丂(丁)&j.仓()).iter().filter(|&乆|丏.严[乆]>丏.乙.佒).min_by_key(|&乆|{(j.map().乌(T[丁],乆),侙(丏.乙.乶(丁),乆),)})}fn 僅(j:&mut
I,丏:&mut 亾<'_>,丩:J,丄:J,万:&mut Vec<L>,){let 丁=丏.丁;for _ in 0..丩{let Some(乆)=俷(j,丏)else{break;};let(x,y)=伧(乆);if!伞(j,L::亢{x,y},万){break;}}for _ in 0..丄{let
Some(q)=丏.下(j.付(丁)&丏.丼&j.乗(丁,1))else{break;};let(x,y)=伧(q);if!伞(j,L::亇{七:1,x,y},万){break;}丏.佸(q);}}fn 互(j:&I)->M{if j.丟().is_some(){return false;}let 丁=j.丣();let
丌=j.丌(丁);let 丱=仡::丽(j,丁,true);j.丗(1-丁).iter().any(|q|丱.丈[q]<=丌)}#[derive(Clone,Copy)]struct 丿{二:J,亿:乴,}const 価:J=J::MAX;const 倳:[乴;8]=[乴::伅,乴::人{丩:0,丄:0},乴::人{丩:0,丄:1},乴::人{丩:0,丄:2},乴::人{丩:0,丄:価,},乴::人{丩:1,丄:0},乴::人{丩:1,丄:1},乴::人{丩:1,丄:価,},];struct
侦<'a>{丮:&'a[丬],众:丬,乮:丿,亱:P<乖>,儋:伆,}impl 侦<'_>{fn 乙(&self,业:丿)->&丬{&self.丮[F::from(业.二)%self.丮.len()]}fn 丆(&self,j:&I,业:丿)->K<L>{侚(j,self.乙(业),业.亿)}}fn
侑(j:&I,丁:F)->Z{let mut hash:Z=0xcbf29ce484222325;let mut 侇=|仿:Z|hash=(hash^仿).wrapping_mul(0x0100000001b3);for(儠,义)in[j.丗(丁),j.丄(丁),j.丩()].into_iter().enumerate(){for
q in 义.iter(){侇(((儠 as Z)<<8)|q as Z);}侇(0xff);}侇(j.丌(丁)as Z);hash}enum 亽{代{习:F,乿:F,丸:亼,佑:Y,},}enum 仐{侳,侣,}struct 乹{亞:亽,丮:K<丬>,众:丬,与:K<丿>,佂:K<Z>,仹:F,两:Y,伤:仐,仆:M,}impl
乹{fn 丽(亞:亽,丮:K<丬>,众:丬)->乹{乹{亞,丮,众,与:K::new(),佂:K::new(),仹:0,两:0,伤:仐::侳,仆:false,}}fn 儻(mut self,伤:仐)->乹{self.伤=伤;self}fn 價(&mut self,j:&I)->M{let l=self;let
儑=matches!(l.亞,亽::代{..});let 僻=!儑&&l.两>0&&l.仹>=l.佂.len();if!l.仆&&(僻||互(j)){l.仆=true;}!l.仆}fn 丝(&mut self){self.仆=true;}fn 丏(&mut self,j:&I,亱:P<乖>)->K<L>{let
l=self;if l.两==0&&matches!(l.亞,亽::代{..}){let 丁=j.丣();let 傠=match l.伤{仐::侳=>false,仐::侣=>丁==1,};if 傠{let 乶=僦(j,丁);for 乙 in l.丮.iter_mut(){if 丁==1{乙.余=乶;}else{乙.佋=乶;}}}}let
俙=侦{丮:&l.丮,众:l.众,乮:丿{二:0,亿:乴::伅,},亱,儋:伆::倹,};let 丁=j.丣();let 僰=l.佂.get(l.仹)==Some(&侑(j,丁));let 僄=matches!(l.亞,亽::代{佑,..}if 佑>0&&j.乁()>=佑);if!僰||僄{let first=l.两==0;l.与=match
l.亞{亽::代{习,乿,丸,..}=>{let 丸=&丸;let 乮=偼;let mut 主=与(j,&l.丮,乮,习,乿,亱,丸,);主.resize(习,乮);主}};l.佂=match l.亞{亽::代{..}=>儒(j,&l.丮,&l.与),};l.仹=0;l.两+=1;}let 业=l.与.get(l.仹).copied().unwrap_or(俙.乮);l.仹+=1;俙.丆(j,业)}}fn
儒(j:&I,丮:&[丬],与:&[丿])->K<Z>{let 丁=j.丣();let mut 俯=K::with_capacity(与.len());let mut 亟=j.clone();for&业 in 与{if 亟.丟().is_some(){break;}俯.push(侑(&亟,丁));亟=佮(&亟,&丆(&亟,丮,业));}俯}const
傔:C=3;struct 伆{习:C,}impl 伆{const 倹:伆=伆{习:傔};}fn 主(j:&I,不:G)->[J;O]{let 丕=j.map().丕;let mut 乑=[J::MAX;O];let mut 乘=不&丕;let mut 乏=乘;let mut d=0u8;while!乘.is_empty(){for
q in 乘.iter(){乑[q]=d;}let 丅=(乘.专()&丕).丘(乏);乏|=丅;乘=丅;d=d.saturating_add(1);}乑}fn 儴(j:&I,一:F)->C{let 丫=主(j,j.丂(一));let 严=主(j,j.丂(1-一));j.map().丕.iter().map(|q|match
丫[q].cmp(&严[q]){_ if 丫[q]==J::MAX=>0,侠=>2,侞=>1,侟=>0,}).sum()}const 偾:[丬;27]=丮();const 偼:丿=丿{二:16,亿:乴::伅,};const fn 丮()->[丬;27]{let 仫=[0,2,4];let 任=[0,3,6];let
仌=[0,1,2];let mut 万=[丬::伴;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 仯=if g>0||t>0{4}else{0};万[i]=丬::伴.儺(仫[g],任[t],0).儹(仯,仌[w]);i+=1;}万}#[derive(Default)]struct
佬{且:C,丢:C,丌:C,亳:C,丳:C,伥:C,丱:C,仞:C,}#[derive(Clone,Copy)]struct 亼{且:C,丢:C,丌:C,丳:C,亳:C,伥:C,丱:C,仞:C,九:C,佲:M,乄:了,}#[derive(Clone,Copy,PartialEq)]enum 了{侮,侥(佤),佥{亮:C},仏(仏),侢,}fn
儦(j:&I,一:F)->[J;O]{let 丫=乤(j,G::q(T[一]));let 严=乤(j,G::q(T[1-一]));let mut 亘=G::Q;let mut 买=G::Q;for c in j.map().丕.iter(){if 丫[c]==J::MAX||严[c]==J::MAX{continue;}if
丫[c]==严[c]{亘.丧(c);}if 丫[c]<=严[c]{买.丧(c);}}let d=乤(j,亘);let mut 万=[J::MAX;O];for c in 买.iter(){万[c]=d[c];}万}fn 傤(j:&I,一:F,亘:&[J;O])->C{let d=乤(j,j.丂(一));(0..O).filter(|&c|亘[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亘[c]){侠=>2,侞=>1,侟=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仏{偶,}impl 仏{fn 份(self,a:C,b:C,d:C)->C{let 仚=(a-b).abs()/2;match self{仏::偶=>a.min(d/2),}}}fn
僈(j:&I,一:F,佼:仏)->[C;O]{let 丫=乤(j,G::q(T[一]));let 严=乤(j,G::q(T[1-一]));let d=C::from(丫[T[1-一]]);let mut 万=[0;O];for c in 0..O{if 丫[c]!=J::MAX&&严[c]!=J::MAX{万[c]=佼.份(C::from(丫[c]),C::from(严[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
佤{傍(C),}impl 佤{fn 份(self,仚:C)->C{match self{佤::傍(亠)=>(亠-仚).max(0).pow(2),}}}type 伯=[C;4];fn 儌(j:&I,一:F)->[C;O]{struct 侨{丂:G,伐:[伩;O],仄:[伩;O],传:[C;O],丳:[C;O],作:伩,}fn
佞(d:&mut 侨,v:F){d.作+=1;d.伐[v]=d.作;d.仄[v]=d.作;d.传[v]=1;for w in(G::q(v).专()&d.丂).iter(){if d.伐[w]==0{佞(d,w);d.传[v]+=d.传[w];d.仄[v]=d.仄[v].min(d.仄[w]);if
d.仄[w]>=d.伐[v]{d.丳[v]+=d.传[w];}}else{d.仄[v]=d.仄[v].min(d.伐[w]);}}}let mut d=侨{丂:j.丂(一),伐:[0;O],仄:[0;O],传:[0;O],丳:[0;O],作:0,};let 争=T[一];if d.丂.上(争){佞(&mut
d,争);}d.丳[争]=0;d.丳}fn 儎(j:&I,一:F)->佬{let 丂=j.丂(一);let 丳=儌(j,一);let 仼=乤(j,G::q(T[1-一]));let mut 万=佬{且:C::from(丂.count()),丢:j.丢(一),丌:j.丌(一),丱:C::MAX,仞:儴(j,一)/2,..佬::default()};for
q in 丂.iter(){if 丳[q]>0{万.亳+=1;万.丳=万.丳.max(丳[q]);}if q!=T[一]&&(G::q(q).专()&丂).count()<=1{万.伥+=1;}万.丱=万.丱.min(C::from(仼[q]));}万}fn 儳(j:&I,一:F,丸:&亼,伖:G)->C{let
僓=C::from((j.丗(一)&伖).count());let s=儎(j,一);let o=丸;o.且*s.且+o.丢*s.丢+o.丌*s.丌-o.丳*s.丳-o.亳*s.亳-o.伥*s.伥-o.丱*s.丱.min(30)+o.仞*s.仞+o.九*僓}fn 佊(j:&I)->G{伇::会(j).佊()}fn
僣(j:&I)->G{let 丫=乤(j,G::q(T[0]));let 严=乤(j,G::q(T[1]));let mut 乵=G::Q;for c in j.map().丕.iter(){if 丫[c]!=J::MAX&&严[c]!=J::MAX&&丫[c].abs_diff(严[c])<=2{乵.丧(c);}}乵}fn
仛(j:&I)->[C;O]{let a=乤(j,G::q(T[0]));let b=乤(j,G::q(T[1]));let mut 万=[C::MAX;O];for c in 0..O{if a[c]!=J::MAX&&b[c]!=J::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
仦{九:G,乵:G,二:[C;O],仛:[C;O],乘:G,亘:[J;O],}impl 仦{fn 会(j:&I,丸:&亼)->仦{let 俲=matches!(丸.乄,了::侮);let mut 二=[0;O];if let 了::侥(債)=丸.乄{for(w,仚)in 二.iter_mut().zip(仛(j)){*w=if
仚==C::MAX{0}else{債.份(仚)};}}if let 了::仏(佼)=丸.乄{二=僈(j,j.丣(),佼);}let(儃,乘)=match 丸.乄{了::佥{..}=>{let r=仛(j);let mut f=G::Q;for(c,&仚)in r.iter().enumerate(){if
仚==0{f.丧(c);}}(r,f)}_=>([C::MAX;O],G::Q),};仦{二,仛:儃,乘,亘:if 丸.乄==了::侢{儦(j,j.丣())}else{[J::MAX;O]},九:if 丸.九!=0||俲{伇::会(j).佊()}else{G::Q},乵:if 俲{僣(j)}else{G::Q},}}}fn
仰(j:&I,一:F,丸:&亼,乛:仦)->伯{let 佘=儳(j,一,丸,乛.九);match 丸.乄{了::侥(_)|了::仏(_)=>{let 丂=j.丂(一);let 儶:C=丂.iter().map(|c|乛.二[c]).sum();[C::from(丂.count()),儶,佘,0]}了::佥{亮}=>{let
丂=j.丂(一);let d=乤(j,丂);let 僇:C=乛.乘.iter().map(|c|C::from(d[c]).min(亮)).sum();[C::from(丂.count()),-僇,佘,0]}了::侢=>[C::from(j.丂(一).count()),傤(j,一,&乛.亘),佘,0,],了::侮=>{let
丗=j.丗(一);let 九=C::from((丗&乛.九).count());let 乵=C::from((丗&乛.乵).count());match 丸.乄{_=>[C::from(j.丂(一).count()),九,乵,佘],}}}}fn 佮(j:&I,丆:&[L])->I{let mut 丅=j.clone();丅.侌(丆);if
丅.丟().is_none(){丅.侌(&[]);}丅}fn 丆(j:&I,丮:&[丬],业:丿)->K<L>{侚(j,&丮[F::from(业.二)%丮.len()],业.亿,)}fn 倃(j:&I,丮:&[丬],与:&[丿],乮:丿,习:F,)->I{let mut 亟=j.clone();for
丏 in 0..习{if 亟.丟().is_some(){break;}let 业=与.get(丏).copied().unwrap_or(乮);亟=佮(&亟,&丆(&亟,丮,业));}亟}fn 儙(j:&I,丮:&[丬],佲:M)->K<(丿,K<L>)>{let mut 万:K<(丿,K<L>)>
=K::new();for 二 in 0..丮.len().min(F::from(J::MAX)){for&亿 in&倳{let 业=丿{二:二 as J,亿,};let c=丆(j,丮,业);if!万.iter().any(|(_,丞)|*丞==c){万.push((业,c));}}}万}fn 傣(j:&I,丮:&[丬],乮:丿,习:F,乿:F,亱:P<乖>,丸:&亼,)->K<丿>{let
丁=j.丣();let 伜=||亱.is_some_and(|t|乖::now()>=t);let 乛=仦::会(j,丸);let 享=|与:&[丿]|仰(&倃(j,丮,与,乮,习),丁,丸,乛);let mut 下:(伯,K<丿>)=(享(&[]),K::new());let mut 乘:K<(I,K<丿>)>
=vec![(j.clone(),K::new())];for 傸 in 0..习{let mut 亯:K<(伯,I,K<丿>)> =K::new();let mut 乏:HashMap<Z,F> =HashMap::new();for(俹,与)in&乘{if 伜(){break;}for(业,c)in
儙(俹,丮,丸.佲){let 丅=佮(俹,&c);let mut 佷=与.clone();佷.push(业);let v=仰(&丅,丁,丸,乛);let 仰=侑(&丅,丁);match 乏.get(&仰){Some(&丵)if 亯[丵].0>=v=>{}Some(&丵)=>亯[丵]=(v,丅,佷),None=>{乏.insert(仰,亯.len());亯.push((v,丅,佷));}}}}if
亯.is_empty(){break;}亯.sort_by(|a,b|b.0 .cmp(&a.0));亯.truncate(乿);let 亴=傸+1==习||伜();for(i,(_,_,与))in 亯.iter().take(if 亴{乿}else{1}).enumerate(){if i>0&&伜(){break;}let
v=享(与);if v>下.0{下=(v,与.clone());}}if 亴{break;}乘=亯.into_iter().map(|(_,s,p)|(s,p)).collect();}下.1}fn 与(j:&I,丮:&[丬],乮:丿,习:F,僢:F,亱:P<乖>,丸:&亼,)->K<丿>{let 丁=j.丣();let
乛=仦::会(j,丸);let 享=|与:&[丿]|仰(&倃(j,丮,与,乮,习),丁,丸,乛);let mut 下:(伯,K<丿>)=(享(&[]),K::new());let mut 乿=2;loop{let 乍=傣(j,丮,乮,习,乿,亱,丸);let v=享(&乍);if v>下.0{下=(v,乍);}let
伜=亱.is_some_and(|t|乖::now()>=t);if 伜||(亱.is_none()&&乿>=僢){break;}乿*=2;}下.1}const 傅:Y=7;fn 俾(一:F,乶:M)->丬{丬{佒:J::MAX,亰:2,佅:18,伵:0,余:乶&&一==1,佋:乶&&一==0,..丬::伴}}fn
個(j:&I,丁:F,乶:M)->C{let mut j=j.clone();let 丷=俾(丁,乶);let 严=俾(1-丁,false);loop{if j.丟().is_some()||j.乁()>=傅||互(&j){break;}let 乙=if j.丣()==丁{&丷}else{&严};let
丆=侚(&j,乙,乴::伅);j.侌(&丆);}let 丫=乤(&j,j.丂(丁));let 丞=乤(&j,j.丂(1-丁));let mut 侊=0;for c in j.map().丕.iter(){match 丫[c].cmp(&丞[c]){侠=>侊+=1,侟=>侊-=1,侞=>{}}}侊}fn
僦(j:&I,丁:F)->M{個(j,丁,true)>=個(j,丁,false)}const 偌:F=4+12;fn 习(侃:impl BufRead,mut 位:impl Write,mut 佰:impl FnMut(&str,&str,Y,乖)->乜,)->Result<(),乜>{let mut
乂=侯{倇:侃};let Some(first)=乂.为()?else{return Ok(());};let mut 仮=format!("{first}\n");乂.take(东(&first,"mine spot count")?,&mut 仮)?;let mut 丏=0;loop{let Some(first)=乂.为()?else{return
Ok(());};let 乔=乖::now();丏+=1;let mut 亓=format!("{first}\n");乂.take(偌-1,&mut 亓)?;for 乡 in["building count","unit count"]{let 为=乂.倉()?;let n=东(&为,乡)?;亓.push_str(&为);亓.push('\n');乂.take(n,&mut
亓)?;}let 佰=佰(&仮,&亓,丏,乔);writeln!(位,"{}",佰).and_then(|()|位.flush()).map_err(|仔|format!("turn {}: cannot write the answer: {}",丏,仔))?;}}struct 侯<R>{倇:R,}impl<R:BufRead>侯<R>{fn
为(&mut self)->Result<P<乜>,乜>{let mut 为=乜::new();match self.倇.read_line(&mut 为){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(为.trim_end_matches(['\r','\n']).to_string())),Err(仔)=>Err(format!("cannot read input: {}",仔)),}}fn
倉(&mut self)->Result<乜,乜>{self.为()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亓:&mut String)->Result<(),乜>{for
_ in 0..n{亓.push_str(&self.倉()?);亓.push('\n');}Ok(())}}fn 东(为:&str,乡:&str)->Result<F,乜>{match 为.trim().parse::<F>(){Ok(n)if n<=偠=>Ok(n),_=>Err(format!("bad {} {:?}",乡,为)),}}const
偠:F=144;const 傏:C=3;const 偕:C=2;const 偤:F=16;fn 僷(j:&I,万:&mut Vec<L>){let 一=j.丣();let mut 亞=侴{s:j.clone(),一,久:1-一,世:T[1-一],佄:T[一],丏:j.乁(),万,};亞.伟();}struct
侴<'a>{s:I,一:F,久:F,世:F,佄:F,丏:Y,万:&'a mut Vec<L>,}fn 你(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 侈(丠:Y,q:F)->L{let(x,y)=你(q);L::五{丠,x,y}}fn 倣(七:J,q:F)->L{let(x,y)=你(q);L::亇{七,x,y}}impl
侴<'_>{fn 伟(&mut self){let l=self;if l.仃(){return;}l.亜();if l.仃(){return;}l.予();l.儬();}fn 乑(&self,不:F,乕:F)->C{C::from(self.s.map().乌(不,乕))}fn 乇(&mut self,丒:L)->M{let
乪=self.s.乇(丒);if 乪{self.万.push(丒);}乪}fn 仾(&self,串:&I)->M{串.丟()==Some(乸::亖(self.一))}fn 仃(&mut self)->M{let l=self;if l.s.丟().is_some(){return false;}for
q in l.s.些().iter(){if l.乑(q,l.世)!=1{continue;}let Some((丠,_))=l.s.仍(q)else{continue;};let 丒=侈(丠,l.世);let mut 串=l.s.clone();if 串.乇(丒)&&l.仾(&串){return l.乇(丒);}}let
Some(乊)=l.催()else{return false;};let mut 串=l.s.clone();if!乊.iter().all(|&丒|串.乇(丒))||!l.仾(&串){return false;}for 丒 in 乊{l.乇(丒);}true}fn 催(&self)->P<K<L>>{let
l=self;const 侪:C=C::MAX;let 云=l.s.丶().亚();let 丰:K<G> =(1..=云).map(|七|l.s.乗(l.一,七)).collect();let 伓=|q:F|{丰.iter().position(|义|义.上(q)).map(|三|(三 as J+1,10*(三
as C+1)))};let 丂=l.s.丂(l.一);let mut 丈=[侪;O];let mut 么=[F::MAX;O];let mut 乪=[false;O];for q in 丂.iter(){丈[q]=0;}loop{let mut 丅:P<F> =None;for q in 0..O{if!乪[q]&&丈[q]<侪&&丅.is_none_or(|n|丈[q]<丈[n]){丅=Some(q);}}let
Some(q)=丅 else{break;};if 丈[q]>l.s.丌(l.一){break;}乪[q]=true;if q==l.世{break;}for&乣 in&l.s.map().专[0][q]{if 乣==井{break;}let 乣=F::from(乣);if 乪[乣]||丂.上(乣){continue;}let
Some((_,仇))=伓(乣)else{continue;};if 丈[q]+仇<丈[乣]{丈[乣]=丈[q]+仇;么[乣]=q;}}}if 丈[l.世]>l.s.丌(l.一){return None;}let mut 乊=K::new();let mut q=l.世;while!丂.上(q){let(七,_)=伓(q)?;乊.push(倣(七,q));q=么[q];}乊.reverse();Some(乊)}fn
亨(&self,个:&I)->C{let(丁,介)=(self.一,self.久);let 么=&self.s;let 东=|义:G|C::from(义.count());let 丐=东(个.丗(丁))-东(么.丗(丁));let 佚=东(么.丗(介))-东(个.丗(介));let 僟=东(么.丂(介))-东(个.丂(介));let
佇=么.件(介)-个.件(介);let 丩=东(么.丩()&么.丗(介))-东(个.丩()&个.丗(介));12*丐+20*佚+8*(僟-佚).max(0)+5*佇+25*丩}fn 倔(&self,q:F)->C{let l=self;let 乆=l.s.map().丨.上(q);if 乆&&l.s.丶().伷()&&!l.s.丗(l.一).上(q){20}else{0}}fn
俟(&self,丑:C)->M{let l=self;l.s.丄(l.久).iter().any(|q|l.乑(q,l.佄)<=丑)}fn 亜(&mut self){let l=self;let mut 丄:K<(C,F)> =l.s.些().iter().map(|q|(l.乑(q,l.世),q)).collect();丄.sort_unstable();for(仂,q)in
丄{if l.s.丟().is_some(){return;}let Some((丠,七))=l.s.仍(q)else{continue;};let 丰=l.s.乗(l.一,七);let 乣=l.s.map().专[l.一][q];let mut 下:P<(C,F)> =None;for&丅 in 乣.iter().take_while(|&&丅|丅!=井){let
丅=F::from(丅);if!丰.上(丅){continue;}let mut 串=l.s.clone();if!串.乇(侈(丠,丅)){continue;}let 丛=if l.仾(&串){100000}else{l.亨(&串)+10*(仂-l.乑(丅,l.世))+l.倔(丅)};if 下.is_none_or(|(亠,_)|丛>亠){下=Some((丛,丅));}}if
let Some((丛,丅))=下{if 丛>0{l.乇(侈(丠,丅));}}}}fn 予(&mut self){let l=self;if l.s.丟().is_some(){return;}if l.俟(傏){l.儨();}else{l.丩();}}fn 儨(&mut self){let l=self;if!l.s.丶().伈()||l.s.丌(l.一)<亡{return;}let
乣=l.s.map().专[l.一][l.佄];let 且:K<F> =乣.iter().take_while(|&&q|q!=井).map(|&q|F::from(q)).collect();let 丷=l.s.丗(l.一);if 且.iter().any(|&q|丷.上(q)&&l.s.乳().上(q)){return;}for
q in 且{let(x,y)=你(q);if l.乇(L::于{x,y}){return;}}}fn 丩(&mut self){let l=self;if!l.s.丶().伷(){return;}while l.s.丌(l.一)>=亡{let 丼=l.s.map().丨&l.s.丗(l.一)&l.s.丂(l.一)&l.s.仓();let
Some(q)=丼.iter().min_by_key(|&q|(l.乑(q,l.佄),q))else{return;};let(x,y)=你(q);if!l.乇(L::亢{x,y}){return;}}}fn 儬(&mut self){let l=self;let 倊=if l.丏<=3{0}else{5};for
_ in 0..偤{if l.s.丟().is_some(){return;}let 丌=l.s.丌(l.一);if 丌<10{return;}let 僕=l.俟(偕);let 乥=l.s.付(l.一);let mut 下:P<(C,L)> =None;let mut 侓:P<(C,L)> =None;let
mut 俄=G::Q;for 七 in 1..=l.s.丶().亚(){let 丰=l.s.乗(l.一,七);let 亶=(乥&丰).丘(俄);俄=丰;let 仇=10*C::from(七);if 仇>丌{continue;}for q in 亶.iter(){let 丒=倣(七,q);let mut
串=l.s.clone();if!串.乇(丒){continue;}let 乫=串.丌(l.一);let 丢=串.丢(l.一);let 佇=l.s.件(l.久)-串.件(l.久);let 傝=if 佇>0&&僕{乫+丢>=0}else{丢>=0&&(乫>=倊||佇>0)};if!傝{continue;}let
亨=l.亨(&串);let 丛=亨+l.倔(q)-6*l.乑(q,l.世)-10*(C::from(七)-1);if 亨>0{if 下.is_none_or(|(亠,_)|丛>亠){下=Some((丛,丒));}}else if 丢>=3&&乫>=倊+10&&七==1{if 侓.is_none_or(|(亠,_)|丛>亠){侓=Some((丛,丒));}}}}let
Some((_,丒))=下.or(侓)else{return;};if!l.乇(丒){return;}}}}fn 僎(j:&I,万:&mut Vec<L>){万.clear();僷(j,万);}const 乩:C=C::MAX;const 偣:F=8;struct 仡{丈:[C;O],么:[J;O],}fn
伿(j:&I,一:F,亜:M,世:F)->C{俕(j,一,亅(j,一,亜),世)}fn 俕(j:&I,一:F,亅:G,世:F)->C{let mut 丈=乩;伕(j,一,亅,|业,丽|{if 丽.上(世){丈=10*业 as C;}丈!=乩});丈}fn 俖(j:&I,一:F,亅:G,世:F,丑:C,)->C{let
mut 丈=乩;伕(j,一,亅,|业,丽|{if 10*业 as C>丑{return true;}if 丽.上(世){丈=10*业 as C;}丈!=乩});丈}fn 僽(j:&I,一:F,亅:G,丯:C,世:F,丑:C,)->(G,C){let mut 互=G::Q;let mut 丈=乩;伕(j,一,亅,|业,丽|{let
丵=10*业 as C;if 丵>丯&&(丵>丑||丈!=乩){return true;}if 丵<=丯{互|=丽;}if 丵<=丑&&丈==乩&&丽.上(世){丈=丵;}丈!=乩&&丵+10>丯});(互.丘(j.丂(一)),丈)}fn 傮(j:&I,一:F,亜:M,世:F,丑:C,)->C{俖(j,一,亅(j,一,亜),世,丑)}fn
僾(j:&I,一:F,亅:G,丯:C)->G{let mut 互=G::Q;伕(j,一,亅,|业,丽|{if 10*业 as C>丯{return true;}互|=丽;false});互.丘(j.丂(一))}fn 傰(j:&I,一:F,亅:G)->[C;O]{let mut 仑=[乩;O];伕(j,一,亅,|业,丽|{for
q in 丽.iter(){仑[q]=10*业 as C;}false});仑}fn 亅(j:&I,一:F,亜:M)->G{if 亜&&一==j.丣(){j.些()}else{G::Q}}fn 伕(j:&I,一:F,亅:G,mut 佞:impl FnMut(F,G)->M,){let 云=j.丶().亚();let
mut 伓=[G::Q;3];let mut 乗=[G::Q;3];let mut 乏=G::Q;for 七 in 1..=云{let 义=j.乗(一,七);乗[F::from(七)-1]=义;伓[F::from(七)-1]=义.丘(乏);乏|=义;}let mut 乃=[j.丂(一),G::Q,G::Q,G::Q];let
僨=亅&j.丄(一);for 七 in 1..=云{let 儢=僨&j.仝(七);乃[0]|=儢.专()&乗[F::from(七)-1];}let mut 乪=G::Q;for 业 in 0..{let 丽=乃[业%4].丘(乪);乃[业%4]=G::Q;if 佞(业,丽){return;}乪|=丽;let
丅=丽.专().丘(乪);for(傞,且)in 伓.iter().enumerate(){乃[(业+傞+1)%4]|=丅&*且;}if 乃.iter().all(|义|义.丘(乪).is_empty()){break;}}}impl 仡{fn 丽(j:&I,一:F,亜:M)->仡{let 云=F::from(j.丶().亚());let
mut 丰=[G::Q;3];for(三,义)in 丰.iter_mut().enumerate().take(云){*义=j.乗(一,三 as J+1);}let 丂=j.丂(一);let 专=&j.map().专[0];let mut 丈=[乩;O];let mut 么=[井;O];let mut
乃=[0u8;O];let mut 东=0;let mut 倐=G::Q;for q in 丂.iter(){丈[q]=0;乃[东]=q as J;东+=1;}if 亜&&一==j.丣(){for 不 in j.些().iter(){let Some(七)=j.儰(不)else{continue;};let
主=G::q(不).专()&丰[F::from(七)-1];for q in 主.iter(){if 丈[q]!=0{丈[q]=0;乃[东]=q as J;东+=1;}}}}while 东>0{let mut 下=0;for 三 in 1..东{let(a,b)=(F::from(乃[三]),F::from(乃[下]));if(丈[a],a)<(丈[b],b){下=三;}}let
q=F::from(乃[下]);东-=1;乃[下]=乃[东];倐.丧(q);for&丅 in&专[q]{if 丅==井{break;}let 丅=F::from(丅);if 倐.上(丅)||丂.上(丅){continue;}let Some(七)=丰[..云].iter().position(|义|义.上(丅))else{continue;};let
倢=丈[q]+10*(七 as C+1);if 倢<丈[丅]{if 丈[丅]==乩{乃[东]=丅 as J;东+=1;}丈[丅]=倢;么[丅]=q as J;}}}仡{丈,么}}fn path(&self,世:F)->K<F>{let mut path=K::new();if 世>=O||self.丈[世]==乩{return
path;}let mut q=世;while self.么[q]!=井{path.push(q);q=F::from(self.么[q]);}path.reverse();path}}struct 伬{丆:K<L>,丈:C,}fn 僡(j:&I,一:F,q:F)->P<J>{(1..=j.丶().亚()).find(|&七|j.乗(一,七).上(q))}fn
儂(乒:&mut I,丁:F,仁:F,丯:C,丆:&mut Vec<L>,乾:&mut i64,)->M{loop{if 乒.丟()==Some(乸::亖(丁)){return true;}if 乒.丗(丁).上(仁)&&乒.丂(丁).上(仁){return true;}let 丱=仡::丽(乒,丁,false);let
丈=丱.丈[仁];if 丈==乩||*乾+丈>丯{return false;}let Some(&q)=丱.path(仁).first()else{return false;};let Some(七)=僡(乒,丁,q)else{return false;};let 丒=L::亇{七,x:(q%U)as
J,y:(q/U)as J,};if!乒.乇(丒){return false;}*乾+=10*C::from(七);丆.push(丒);}}fn 俁(j:&I,丁:F,働:&[F],丯:C)->P<伬>{let mut 乒=j.clone();let mut 丆=K::new();let mut 乾=0;for&仁
in 働{if!儂(&mut 乒,丁,仁,丯,&mut 丆,&mut 乾){return None;}}(乾<=丯).then_some(伬{丆,丈:乾,})}fn 儭(j:&I,丁:F,世:F)->C{let 丕=j.map().丕;let 丗=j.丗(丁)&丕;let 俎=|mut 乀:G|loop{let
丅=乀|(乀.专()&丗);if 丅==乀{return 乀;}乀=丅;};let mut 乀=俎(j.丂(丁));let mut 主=0;while!乀.上(世){let 丽=乀.专().丘(乀)&丕;if 丽.is_empty(){return C::MAX/20;}乀=俎(乀|丽);主+=1;}主}fn
佶(j:&I,世:F,丯:C)->P<伬>{if 丯<0||j.丟().is_some()||世>=O||j.map().乧.上(世){return None;}let 丁=j.丣();if j.丗(丁).上(世)&&j.丂(丁).上(世){return Some(伬{丆:K::new(),丈:0,});}if
10*儭(j,丁,世)>丯{return None;}let mut 下=俁(j,丁,&[世],丯);let first=仡::丽(j,丁,false);let mut 乳:K<F> =(j.乳()&j.丗(1-丁)).iter().filter(|&乲|乲!=世&&first.丈[乲]!=乩).collect();乳.sort_by_key(|&乲|(j.map().乌(乲,世),乲));乳.truncate(偣);for
乲 in 乳{if let Some(乊)=俁(j,丁,&[乲,世],丯){if 下.as_ref().is_none_or(|亠|乊.丈<亠.丈){下=Some(乊);}}}下}const 偢:F=20000;struct 伮{丆:K<L>,丈:C,且:C,丄:C,予:C,丢:C,両:C,}struct
佧{且:C,丄:C,予:C,}fn 俫(j:&I,一:F)->佧{let 丂=j.丂(一);let 丄=j.丄(一)&丂;let 丛=供(j,丄);佧{且:C::from(丂.count()),丄:丛,予:C::from(((j.丩()|j.乳())&丂).count()),}}struct 侶{丁:F,伀:G,么:佧,丢:C,仵:F,丯:C,仸:F,path:K<L>,乍:K<伮>,index:HashMap<伄,F,BuildHasherDefault<DefaultHasher>>,}type
伄=[Z;3];fn 儸(mut 乻:伄,q:F)->伄{乻[q/64]|=1<<(q%64);乻}impl 侶{fn 俜(&mut self,乒:&I,亴:P<F>,佚:伄,丈:C,)->M{let l=self;let 丁=l.丁;let 亶=match 亴{None=>乒.付(丁),Some(q)=>G::q(q).专(),}&l.伀;let
亶=亶.丘(乒.丗(丁));let mut 丰=[G::Q;3];for 七 in 1..=乒.丶().亚(){丰[F::from(七)-1]=乒.乗(丁,七);}for q in 亶.iter(){let 云=F::from(乒.丶().亚());let Some(三)=丰[..云].iter().position(|义|义.上(q))else{continue;};let
七=三 as J+1;let 仇=10*C::from(七);if 丈+仇>l.丯{continue;}if l.仸>=偢{return false;}l.仸+=1;let mut 丅=乒.clone();let 丒=L::亇{七,x:(q%U)as J,y:(q/U)as J,};if!丅.乇(丒){continue;}l.path.push(丒);let
丧=儸(佚,q);l.僿(&丅,丧,丈+仇);let 傷=l.path.len()<l.仵&&丅.丟().is_none();let 僋=!傷||l.俜(&丅,Some(q),丧,丈+仇);l.path.pop();if!僋{return false;}}true}fn 僿(&mut self,个:&I,丧:伄,丈:C){let
l=self;let 伛=1-l.丁;let 乼=俫(个,伛);let 且=l.么.且-乼.且;let 丄=l.么.丄-乼.丄;if 且<=0&&丄<=0{return;}let 予=l.么.予-乼.予;let 丢=个.丢(l.丁)-l.丢;let 儼=个.丟()==Some(乸::亖(l.丁));let
両=if 儼{C::MAX/2}else{3*且+丄+10*予+2*丢-丈};if let Some(&丵)=l.index.get(&丧){if 丈>=l.乍[丵].丈{return;}}let 丳=伮{丆:l.path.clone(),丈,且,丄,予,丢,両,};match l.index.get(&丧){Some(&丵)=>l.乍[丵]=丳,None=>{l.index.insert(丧,l.乍.len());l.乍.push(丳);}}}}fn
俚(j:&I,仵:F,丯:C,丑:F)->K<伮>{临(j,仵,丯,丑).0}fn 临(j:&I,仵:F,丯:C,丑:F)->(K<伮>,F){if j.丟().is_some()||仵==0||丑==0{return(K::new(),0);}let 丁=j.丣();let 伛=1-丁;let mut
伟=侶{丁,伀:j.丗(伛)|j.丗(伛).专(),么:俫(j,伛),丢:j.丢(丁),仵,丯,仸:0,path:K::new(),乍:K::new(),index:HashMap::default(),};伟.俜(j,None,[0;3],0);let 仸=伟.仸;let mut 乍=伟.乍;乍.sort_by(|a,b|b.両.cmp(&a.両).then(a.丈.cmp(&b.丈)));乍.truncate(丑);(乍,仸)}const
以:C=1000000;const 佩:C=200;fn 侒(j:&I,一:F)->[C;5]{let 丂=j.丂(一);let 丄=供(j,j.丄(一)&丂);[j.丌(一),3*j.丢(一),4*C::from(丂.count()),丄,10*C::from((j.乳()&丂).count()),]}fn
供(j:&I,且:G)->C{(1..=3u8).map(|七|{10*C::from(七)*C::from((且&j.仝(七)).count())}).sum()}fn 买(j:&I,一:F)->C{侒(j,一).iter().sum()}fn 俴(j:&I,一:F,乬:G)->C{let 丑=j.丌(一)+j.丢(一)+佩;俤(j,一,俖(j,一,乬,T[1-一],丑),)}fn
俳(j:&I,一:F,乬:G)->(C,G){let 丯=j.丌(一)+j.丢(一);let(丱,丈)=僽(j,一,乬,丯,T[1-一],丯+佩,);(俤(j,一,丈),丱)}fn 俤(j:&I,一:F,丈:C)->C{if 丈==乩{return C::MIN;}j.丌(一)+j.丢(一)-丈}fn
住(仴:C)->C{仴.clamp(-佩,0)}fn 僃(j:&I,一:F,乬:[G;2],)->(C,[C;2]){let 丞=1-一;俠(j,一,||{[俴(j,一,乬[0]),俴(j,丞,乬[1]),]})}fn 俠(j:&I,一:F,亩:impl FnOnce()->[C;2],)->(C,[C;2]){let
丞=1-一;match j.丟(){Some(乸::亖(儷))=>{return(if 儷==一{以}else{-以},[0,0])}Some(乸::侩)=>return(0,[0,0]),None=>{}}let mut 両=买(j,一)-买(j,丞);if 一==j.丣(){let mut 丅=j.clone();丅.休();if
丅.丟().is_none()&&傮(&丅,丞,true,T[一],丅.丌(丞))!=乩{両-=以/2;}}let 亩=亩();(両+住(亩[0])-住(亩[1]),亩)}
