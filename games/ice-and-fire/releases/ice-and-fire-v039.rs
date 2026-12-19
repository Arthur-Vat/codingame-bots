// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 伦=u16;type Y=u32;type Z=u64;type 伀=u128;type 伥=i32;type C=i64;type 乨=f64;type M=bool;type 乜=String;type 乖=Instant;type K<T>=Vec<T>;type
P<T>=Option<T>;use std::cell::RefCell as 供;use std::cmp::Ordering::Equal as 侜;use std::cmp::Ordering::Greater as 依;use std::cmp::Ordering::Less as 侞;use
std::cmp::Reverse as 企;use std::env::var as 儶;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::collections::hash_map::DefaultHasher;use
std::hash::BuildHasherDefault;use std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use
std::time::{Duration,Instant};const 偊:M=true;fn 僊(j:&I,q:F,传:C,丱:G,义:C)->M{let 丁=j.丢();let 乄=1-丁;let 俩=偊&&义<=j.下(乄)+2*j.両(乄).max(0);let 仿=G::q(q)|G::q(q).专();if!俩&&(仿&丱).is_empty(){return
false;}let(x,y)=亍(q);let mut 个=j.clone();if!个.乆(L::于{x,y}){return false;}if 侖(&个,丁)<传{return true;}俩&&似(&个,乄,false,T[丁])>义}const 偯:J=2;const 偽:J=1;const
债:J=2;const 倲:M=false;fn 倒(j:&I,乄:F)->[C;O]{傪(j,乄,乬(j,乄))}fn 俓(丧:G,仏:&[C;O])->G{let 伕=丧.iter().map(|q|仏[q]).max();let mut 上=G::Q;for q in 丧.iter(){if Some(仏[q])==伕{上.並(q);}}上}fn
傮(j:&I,丁:F,僘:G,q:F)->M{let 伖=!j.丘(丁).丌(q)&&!j.丘(1-丁).丌(q);伖&&(G::q(q).专()&僘.丗(j.丘(丁))).is_empty()}const 偙:F=4;const 侢:F=5;#[derive(Clone)]enum 丹{仞(L),人(K<L>),}impl
丹{fn 丆(&self)->&[L]{match self{丹::仞(丒)=>std::slice::from_ref(丒),丹::人(丆)=>丆,}}}fn 亍(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 俢(j:&I,万:&mut Vec<丹>){万.clear();if
j.丞().is_some(){return;}let 丁=j.丢();let 云=j.丶().亚();let mut 丰=[G::Q;4];for 七 in 1..=云{丰[F::from(七)]=j.乗(丁,七);}for 不 in j.些().iter(){let Some((丟,七))=j.仚(不)else{continue;};let
主=G::q(不).专()&丰[F::from(七)];for 乕 in 主.iter(){let(x,y)=亍(乕);万.push(丹::仞(L::五{丟,x,y}));}}let 下=j.下(丁);let 丂=j.丂(丁);let 乥=j.仕(丁);let 儤=match 偯{0=>乥,1=>{let
伉=j.map().丕.丗(丂).专()&丂;乥.丗(丂)|伉}_=>乥.丗(丂),};for 七 in 1..=云{let 三=10*C::from(七);if 下<三{break;}let mut 且=儤&丰[F::from(七)];for 僚 in 1..七{且=且.丗(丰[F::from(僚)]);}let
儍=倲&&七==1&&j.乁()>=伯;for q in 且.iter(){if 儍&&傮(j,丁,丰[1],q){continue;}let(x,y)=亍(q);万.push(丹::仞(L::亇{七,x,y}));}}if 下>=亡{let 丼=j.丘(丁)&乥&j.仑();if j.丶().伴(){let
mut 丧=丼&j.map().丧;if 丧.count()>=2{丧=俓(丧,&倒(j,1-丁));}for q in 丧.iter(){let(x,y)=亍(q);万.push(丹::仞(L::亢{x,y}));}}if j.丶().伇(){let 伉=j.map().丕.丗(j.丘(丁)).专();let
且=(丼&伉).丗(j.map().丧);let 丱=丱(j,1-丁);let 传=C::from((丱&j.丂(丁)).count());let 义=似(j,1-丁,false,T[丁]);let 乎={G::Q};for q in 且.iter().filter(|&q|{let 仿=G::q(q)|G::q(q).专();!(仿&乎).is_empty()||僊(j,q,传,丱,义)}){let(x,y)=亍(q);万.push(丹::仞(L::于{x,y}));}}}let
僉=match 偽{1=>亡,2=>10,_=>C::MAX,};if 下>=僉{let 丱=丱(j,1-丁);let 伖=j.map().丕.丗(j.丘(丁)|j.丘(1-丁));for 不 in(j.些()&丱).iter(){let Some((丟,七))=j.仚(不)else{continue;};let
主=G::q(不).专()&丰[F::from(七)]&伖;let(佼,佽)=亍(不);let 佀={if j.map().丧.丌(不){continue;}L::于{x:佼,y:佽}};for 乕 in 主.iter(){let(x,y)=亍(乕);万.push(丹::人(vec![L::五{丟,x,y},佀]));}}}if
下>=亡&&j.丶().伇(){僀(j,&丰,万);}for 丳 in 俖(j,侢,下,偙){if 丳.丆.len()>1{万.push(丹::人(丳.丆));}}if let Some(义)=佴(j,T[1-丁],下){if 义.丆.len()>1{万.push(丹::人(义.丆));}}}fn 僀(j:&I,丰:&[G;4],万:&mut
Vec<丹>){let 丁=j.丢();let 乄=1-丁;let 丱=丱(j,乄);let 丬=j.丘(丁);let 丨=j.丘(乄);let 伉=丨.专();let 丧=j.map().丧;for 不 in(j.些()&丱&j.丂(丁)).iter(){if 丧.丌(不){continue;}let
Some((丟,七))=j.仚(不)else{continue;};let 傚=j.map().之(不,T[乄]);let 主=G::q(不).专()&丰[F::from(七)];let(佼,佽)=亍(不);for 乕 in 主.iter(){let 佬=match 债{1=>丬.丌(乕)&&j.map().之(乕,T[乄])>傚,2=>丬.丌(乕)&&伉.丌(乕),_=>丬.丌(乕)||(丨.丌(乕)&&乕!=T[乄]),};if!佬{continue;}let(x,y)=亍(乕);万.push(丹::人(vec![L::五{丟,x,y},L::于{x:佼,y:佽},]));}}}const
伯:Y=9;const 侯:J=2;const 傉:C=5;fn 乬(j:&I,一:F)->G{侇(j,一,侯)}fn 侇(j:&I,一:F,不:J)->G{let mut 乬=G::Q;if 不>3{return 乬;}for 七 in 不.max(1)..=3{乬|=j.仛(七);}乬&j.丄(一)&j.丂(一)}fn
丱(j:&I,买:F)->G{let 丯=j.下(买)+j.両(买);僸(j,买,乬(j,买),丯)}fn 仨(j:&I,一:F)->G{丱(j,1-一)&j.丂(一)}fn 侖(j:&I,一:F)->C{C::from(仨(j,一).count())}const 侮:C=4;fn 僟(且:C)->C{且/侮}fn
严(j:&I,一:F,仨:G)->C{let 丂=j.丂(一);let 严=(j.严()&丂).丗(仨);let 且=C::from(丂.count());let 傡=if j.乁()<=倷{且/倶+倵}else{僟(且)};傡*C::from(严.count())}const 倷:Y=15;const
倵:C=6;const 倶:C=侮;const 偸:C=2;const 偹:J=3;fn 倣(j:&I,一:F)->C{let 丂=j.丂(一);let 乄={j.丂(1-一)};let[a,b,c]=丂.伣();let[e,f,g]=乄.伣();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^一
as Z).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let 丈=(hash as F)&(侸-1);傓.with(|佲|{let mut 佲=佲.borrow_mut();let 伞=&mut 佲[丈];if 伞.0==丂&&伞.1==乄&&伞.2==一
as J+1{return 伞.3;}let 丛={let 丕=j.map().丕;let mut 乥=乄&丕;for _ in 0..偹{乥=(乥|乥.专())&丕;}儮(丂,T[一],乥)};*伞=(丂,乄,一 as J+1,丛);丛})}const 侸:F=1<<15;thread_local!{static
傓:供<K<(G,G,J,C)>> =供::new(vec![(G::Q,G::Q,0,0);侸]);}fn 僴(丂:G)->G{let n=丂.佐();let s=丂.佑();let e=丂.倍();let w=丂.倎();let 僤=e.佐();let 僥=w.佐();let 儂=e.佑();let
儗=w.佑();let 僒=[n&僤&e,e&儂&s,s&儗&w,w&僥&n];let 亸=|a:G,b:G|(a|b).丗(a&b);let 侻=|[a,b,c,d]:[G;4]|{let(倈,俄)=(亸(a,b),a&b);let(倉,俆)=(亸(c,d),c&d);let t=倈&倉;let 俅=亸(俄,俆);(亸(倈,倉),亸(俅,t),(俄&俆)|(t&俅))};let(僋,俥,僌)=侻([n,e,s,w]);let(傶,俙,傷)=侻(僒);let
便=傶.丗(僋);let 倨=亸(俥,俙);let 傫=亸(倨,便);let 傛=俙.丗(俥)|便.丗(倨);let 催=亸(亸(僌,傷),傛);丂&(傫|催)}fn 儮(丂:G,争:F,乥:G)->C{if!丂.丌(争){return 0;}let 乱=丂.count();let mut 亳=0i64;let
mut 伕=0i64;for v in(僴(丂)&乥).iter(){if v==争{continue;}let 乮=丂.丗(G::q(v));let mut 乭=G::q(争);loop{let 丅=(乭|乭.专())&乮;if 丅==乭{break;}乭=丅;}let 丳=C::from(乱-1-乭.count());if
丳>0{亳+=4;伕=伕.max(4*丳);}}(亳+伕)/4}fn 儆(j:&I,一:F)->C{偸*(倣(j,1-一)-倣(j,一))}fn 俗(j:&I,一:F)->C{if j.下(一)+j.両(一)>=0{return 0;}侙(j,j.丄(一)&j.丂(一))}const 偘:C=15;const
傑:[C;2]=[3,1];const 傏:[C;2]=[4,20];fn 儕(j:&I,一:F)->[C;2]{let 丄=j.丄(一)&j.丂(一);[2,3].map(|七|C::from((丄&j.仛(七)).count()))}fn 候(j:&I,一:F)->C{let[借,儜]=儕(j,一);let
俀=|七:F|(3-傑[七])*傏[七];-偘*借+俀(0)*借+俀(1)*儜}const 偉:C=0;const 偌:C=2;const 偋:C=100;fn 倓(仳:C)->C{if 仳<0{return 0;}偉+偌*仳.min(偋)/2}const 佥:J=2;const 偏:C=2;const
侫:C=4;const 偎:J=3;fn 亲(j:&I,一:F)->C{let 丕=j.map().丕;let mut 丄=G::Q;for 七 in 1..=偎.min(3){丄|=j.仛(七);}let 丄=丄&j.丄(一)&j.丂(一);let mut 亷=丕.丗(j.丘(一));let mut
仐=G::Q;let mut 主=0;for 之 in 1..=侫{亷=(亷|亷.专())&丕;let 仁=(丄&亷).丗(仐);主+=(之-1)*C::from(仁.count());仐|=仁;}主+=侫*C::from(丄.丗(仐).count());偏*主}const 傄:C=2;const 傁:Y=9;const
傀:C=3;const 傂:M=false;const 傃:C=0;fn 佔(j:&I,一:F)->C{儖(j,一,(傄,傁,傀,傂,傃),)}fn 儖(j:&I,一:F,(业,不,亮,佀,俻):(C,Y,C,M,C),)->C{if 业==0||j.乁()<不{return 0;}let 丕=j.map().丕;let
mut 丄=j.丄(一)&j.丂(一)&j.仛(1);if 佀{let mut 乥=j.丄(1-一);for _ in 0..2{乥=(乥|乥.专())&丕;}丄=丄.丗(乥);}if 丄==G::Q{return 0;}let 倛=j.乗(一,1).丗(j.丘(一));let 僽=j.丘(一)|倛;let
mut 亷=倛;let mut 仐=G::Q;let mut 主=0;let mut 俼=0;for 之 in 1..亮{亷=(亷|亷.专())&僽;let 仁=(丄&亷).丗(仐);主+=(之-1)*C::from(仁.count());if 之==1&&俻!=0&&一==j.丢(){俼=C::from((仁&j.些()).count());}仐|=仁;}主+=(亮-1)*C::from(丄.丗(仐).count());业*主+俻*俼}fn
亰(j:&I,一:F)->C{{return 0;}}fn 俔(j:&I,一:F)->C{{return 0;}}fn 們(j:&I,一:F,仨:G)->C{{return 0;}}const 偓:C=5;const 偔:C=6;fn 仅(j:&I,一:F)->C{if j.乁()<伯{return
0;}let 僫=j.丄(一)&j.丂(一)&j.仛(1);偔*(C::from(僫.count())-偓).max(0)}const 傒:C=8;fn 乘(j:&I,一:F)->(G,G){let 丂=j.丂(一);let 亘=丂&j.丘(1-一).专();let 乳=j.乳()&丂;(亘,亘&(乳|乳.专()))}fn
倢(j:&I,一:F)->C{傒*C::from(乘(j,一).1 .count())}const 偀:C=4;const 倿:C=0;const 偁:Y=14;const 倾:C=2;fn 仜(j:&I,一:F)->C{{return 0;}}struct 侪{丕:G,乵:G,九:G,}thread_local!{static
偂:供<P<侪>> =const{供::new(None)};}fn 僆(j:&I)->(G,G){偂.with(|q|{let mut 乛=q.borrow_mut();let 丕=j.map().丕;if 乛.as_ref().is_none_or(|z|z.丕!=丕){let 付=付(j);let
mut 乵=G::Q;for c in 丕.iter(){if 付[c]<=倾{乵.並(c);}}*乛=Some(侪{丕,乵,九:佇(j),});}乛.as_ref().map_or((G::Q,G::Q),|z|(z.乵,z.九))})}fn 什(j:&I,一:F)->C{if j.乁()>偁{return
0;}let(乵,九)=僆(j);let mut 乱=0;let 东=|么:G|C::from(么.count());let(丷,丨)=(j.丂(一),j.丂(1-一));乱+=偀*(东(丷&乵)-东(丨&乵));乱+=倿*(东(丷&九)-东(丨&九));乱}fn 僃(j:&I,一:F)->C{{return
0;}}const 侵:F=17;const 傔:[C;侵]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn 亊(佘:C,仼:C)->C{if 仼==100{佘}else{佘*仼/100}}fn 傻(j:&I,一:F)->C{傼(j,一,&傔)}#[inline(always)]fn
傼(j:&I,一:F,w:&[C;侵])->C{let 乬=[侇(j,一,佥),侇(j,1-一,佥),];let 信=侯==佥;let mut 侍=[G::Q;2];let(丠,亩)=if 信{俜(j,一,||{let(丬,僭)=俯(j,一,乬[0]);let(丨,儚)=俯(j,1-一,乬[1]);侍=[僭,儚];[丬,丨]})}else{傽(j,一,乬)};let
倔=倓(亩[0])-倓(亩[1]);if j.丞().is_some(){return 丠+倔;}let mut 丠=丠+亊(倔,w[6]);if w[..6].iter().any(|&x|x!=100){let 丬=侐(j,一);let 丨=侐(j,1-一);for i in 0..5{let 佋=丬[i]-丨[i];丠+=亊(佋,w[i])-佋;}let
倀=佌(亩[0])-佌(亩[1]);丠+=亊(倀,w[5])-倀;}let(丬,丨)=if 信{(侍[1]&j.丂(一),侍[0]&j.丂(1-一),)}else{(仨(j,一),仨(j,1-一))};let 传=C::from(丨.count())-C::from(丬.count());丠-佔(j,一)+佔(j,1-一)-亰(j,一)+亰(j,1-一)-俔(j,一)+俔(j,1-一)-仅(j,一)+仅(j,1-一)+們(j,一,丬)-們(j,1-一,丨)+亊(-2*俗(j,一)+2*俗(j,1-一),w[7])+亊(儆(j,一),w[8])+亊(候(j,一)-候(j,1-一),w[9],)+
亊(-亲(j,一)+亲(j,1-一),w[10])+亊(傉*传/4,w[11])+亊(严(j,一,丬)-严(j,1-一,丨),w[12],)+亊(倢(j,一)-倢(j,1-一),w[13])+亊(什(j,一),w[14])+亊(仜(j,一),w[15])+亊(僃(j,一),w[16])}const 偣:Y=16;const
偑:J=0;const 倸:J=0;const 倹:Y=20;const 偻:J=0;fn 保(丏:Y)->M{(伯..=倹).contains(&丏)}fn 僐(丏:Y)->M{(伯..=偣).contains(&丏)}fn 僿(j:&I)->G{let 丁=j.丢();(j.丂(丁)&j.仑()&j.map().丧).丗(丱(j,1-丁))}fn
傩(j:&I)->P<F>{let 丧=僿(j);if 丧.is_empty(){return None;}let 仏=倒(j,1-j.丢());俓(丧,&仏).iter().next()}fn 儎(j:&I)->(I,K<L>){let mut 个=j.clone();let mut 严=K::new();{return(个,严);}}fn
僑(j:&I)->(I,K<L>){let mut 个=j.clone();let mut 严=K::new();{return(个,严);}}fn 儃(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 伵(j:&I,丆:&[L])->P<I>{let
mut 丅=j.clone();丆.iter().all(|&c|丅.乆(c)).then_some(丅)}fn 儢(j:&I,与:&[L])->K<L>{let 丁=j.丢();let mut 与=与.to_vec();for i in 0..与.len(){if!matches!(与[i],L::于{..}){continue;}let
mut 倦=与.clone();倦.remove(i);let(Some(倥),Some(倧))=(伵(j,&与),伵(j,&倦))else{continue;};if 侖(&倧,丁)>侖(&倥,丁)||似(&倧,1-丁,false,T[丁])<似(&倥,1-丁,false,T[丁]){continue;}let
Some(久)=伵(j,&与[..i]).and_then(|丵|傩(&丵))else{continue;};let(x,y)=亍(久);let mut 串=与.clone();串[i]=L::亢{x,y};if 伵(j,&串).is_some(){与=串;}}与}struct 傇{儻:傎,丄:K<(Y,F,[J;偒])>,}const
伧:F=1;const 偳:F=0;const 侥:P<F> =None;const 倳:乨=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亁{仢,伪,侩,}#[derive(Clone,Copy)]struct 伭{事:Y,亂:F,仇:F,仓:亁,丼:M,}const
健:乨=1000.0;const 倽:伀=50;const 偗:乨=4000.0;const 偖:P<伭> =Some(伭{事:100,亂:2,仇:2,仓:亁::仢,丼:true,});const 偡:F=8*伧;const 偲:F=3*伧;const 做:F=32*伧;const 側:Z=300*伧
as Z;const 倱:乨=0.75;const 偆:P<Y> =Some(7);const 偄:M=false;const 偃:C=10;const 偅:Y=6;#[derive(Clone,Copy)]struct 乐{乓:P<乖>,中:P<乖>,乊:P<乖>,亄:Z,}#[derive(Default)]struct
估{丆:K<L>,佷:F,亥:Z,丙:F,丣:F,俉:F,亦:F,丠:P<C>,举:M,倗:M,会:F,}#[derive(Clone)]struct 乺{丆:K<L>,伋:C,}struct 亭{丆:K<L>,丩:I,first:P<Z>,丐:P<K<乺>>,}type 仝=HashMap<Z,C,BuildHasherDefault<DefaultHasher>>;struct
仠{丁:F,乽:M,丑:乐,亥:Z,仫:仝,仈:P<K<丹>>,体:M,乍:P<伂>,仧:(F,F),}const 偿:C=0;const 倬:M=true;const 倫:M=false;const 倪:P<J> =None;fn 傟(j:&I,丙:&[乺],万:&mut Vec<丹>){let 仇=丙.iter().map(|乚|乚.丆.as_slice());傠(j,仇,(倬,倫,倪),万,);}fn
傠<'a>(j:&I,仇:impl Iterator<Item=&'a[L]>,(乳,专,七):(M,M,P<J>),万:&mut Vec<丹>,){let 丁=j.丢();let 丷=j.丂(丁);let mut 伏=G::Q;for 乚 in 仇{for 丒 in 乚{if let L::亇{x,y,..}|L::五{x,y,..}=*丒{let
q=F::from(y)*U+F::from(x);if 丷.丌(q){伏|=G::q(q);}}}}if 伏.is_empty(){return;}let 丼=j.仑()&丷;let 下=j.下(丁);let 倁=|丒:L,万:&mut Vec<丹>|{if!万.iter().any(|a|a.丆()==[丒]){万.push(丹::仞(丒));}};if
乳&&下>=亡&&j.丶().伇(){let mut 且=伏;if 专{且|=伏.专();}for q in(且&丼).丗(j.map().丧).iter(){let(x,y)=亍(q);倁(L::于{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.丶().亚()){if
下>=10*C::from(七){for q in(伏&丼).iter(){let(x,y)=亍(q);倁(L::亇{七,x,y},万);}}}}fn 佮(j:&mut I,丆:&[L])->M{丆.iter().all(|&丒|j.乆(丒))}fn 乻(丆:&[L])->Z{let mut hash:Z=0xcbf29ce484222325;for
丒 in 丆{let(亃,a,b,c)=match*丒{L::五{丟,x,y}=>(1,Z::from(丟),x,y),L::亇{七,x,y}=>(2,Z::from(七),x,y),L::亢{x,y}=>(3,0,x,y),L::于{x,y}=>(4,0,x,y),};let 仾=亃|a<<8|Z::from(b)<<40|Z::from(c)<<48;hash=(hash^仾).wrapping_mul(0x0100000001b3);}hash}fn
伳(丩:&I,乚:&[L])->I{let mut 丅=丩.clone();丅.伎();for&丒 in 乚{丅.乆(丒);}丅.伎();丅}fn 仂(j:&I)->P<K<L>>{let 丁=j.丢();let 世=T[1-丁];let 份=|串:&I|串.丞()==Some(乸::亖(丁));for
q in j.些().iter(){if j.map().之(q,世)!=1{continue;}let Some((丟,_))=j.仚(q)else{continue;};let(x,y)=亍(世);let 丒=L::五{丟,x,y};let mut 串=j.clone();if 串.乆(丒)&&份(&串){return
Some(vec![丒]);}}let 义=佴(j,世,j.下(丁))?;let mut 串=j.clone();(佮(&mut 串,&义.丆)&&份(&串)).then_some(义.丆)}fn 儔(j:&I,一:F,习:C)->M{let 三=俑(j,一,j.丄(一),T[1-一]);三!=乩&&j.下(一)+习*j.両(一)>=三}fn
倘(j:&I)->M{let 丁=j.丢();{return false;}}impl 仠{fn 係(&self,丩:&I)->M{self.体&&丩.丞()!=Some(乸::亖(self.丁))&&!儔(丩,self.丁,偿)}fn 乾(&self)->M{self.亥>=self.丑.亄||self.丑.乓.is_some_and(|t|乖::now()>=t)}fn
丠(&mut self,丩:&I,丙:&[乺],佱:C)->C{self.亥+=1;self.位(丩,丙,佱)}fn 位(&self,丩:&I,丙:&[乺],佱:C)->C{if 丩.丞()==Some(乸::亖(self.丁)){return 代;}if 丙.is_empty(){return self.丛(丩);}let
mut 作=C::MAX;for 乚 in 丙{作=作.min(self.丛(&伳(丩,&乚.丆)));if 作<=佱{break;}}作}fn 丛(&self,j:&I)->C{let 伶=傻(j,self.丁);match&self.乍{Some(乍)if j.丞().is_none()=>伶+乍.佘(j,self.丁),_=>伶,}}fn
佒(&self,争:&I,乀:&I)->P<傇>{{None}}fn 侼(&self,乢:&mut Vec<丹>){if let Some(乍)=&self.乍{for 僰 in&乍.会{乢.push(丹::人(僰.clone()));}}}#[allow(clippy::too_many_arguments)]fn
僯(&mut self,乀:&I,仦:C,乢:&[丹],乃:&[(C,F)],乪:&mut[M],丙:&[乺],仩:&mut 仝,侂:M,)->(P<(F,I,C)>,M){let mut 上=None;let mut 伷=仦;for&(佉,丈)in 乃{if 乪[丈]{continue;}if 侂&&佉!=C::MAX&&佉<=伷-仦{return(上,true);}if
self.乾(){return(上,false);}乪[丈]=true;let 丆=乢[丈].丆();let mut 丅=乀.clone();if!佮(&mut 丅,丆)||self.係(&丅){仩.insert(乻(丆),C::MIN/4);continue;}let 丠=self.丠(&丅,丙,伷);仩.insert(乻(丆),丠-仦);if
丠>伷{伷=丠;上=Some((丈,丅,丠));}}(上,false)}fn 伹(&mut self,争:&I,丙:&[乺],伈:&[Z],傤:M)->亭{let l=self;let mut first=None;let mut 乀=争.clone();let mut 丆=K::new();let
mut 仦=l.丠(&乀,丙,C::MIN);let mut 仩=仝::default();let mut 乢=K::new();let mut 乃=K::new();while 乀.丞().is_none()&&!l.乾(){if 丆.is_empty()&&傤{match&l.仈{Some(仈)=>乢.clone_from(仈),None=>{俢(&乀,&mut
乢);if let Some(乍)=l.乍.as_ref().filter(|g|g.僧){乢.push(丹::人(乍.与.clone()));}l.侼(&mut 乢);l.仈=Some(乢.clone());}}}else{俢(&乀,&mut 乢);l.侼(&mut 乢);}傟(&乀,丙,&mut
乢);let 佒=l.佒(争,&乀);乃.clear();for(丈,亗)in 乢.iter().enumerate(){let k=乻(亗.丆());let 佉=仩.get(&k).or(l.仫.get(&k)).copied();乃.push((佉.unwrap_or(C::MAX),丈));}let
mut 侌=false;if!侌{乃.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乪=vec![false;乢.len()];if 丆.is_empty(){for(丈,亗)in 乢.iter().enumerate(){乪[丈]=伈.contains(&乻(亗.丆()));}}let
mut 上=None;for 侂 in[true,false]{let(乌,儉)=l.僯(&乀,仦,&乢,&乃,&mut 乪,丙,&mut 仩,侂,);上=乌;if 上.is_some()||!儉{break;}}let Some((丈,丅,丠))=上 else{break;};if 丆.is_empty(){first=Some(乻(乢[丈].丆()));}丆.extend_from_slice(乢[丈].丆());乀=丅;仦=丠;}for(k,亨)in
仩{let 俦=l.仫.entry(k).or_insert(亨);*俦=(*俦).max(亨);}亭{丆,丩:乀,first,丐:None,}}fn 仇(&self,丩:&I)->K<K<L>>{let mut 丅=丩.clone();丅.伎();let mut 万=K::new();if 丅.丞().is_some(){return
万;}let 乽=丅.丢();let 下=丅.下(乽);if let Some(义)=佴(&丅,T[self.丁],下){万.push(义.丆);}for 丳 in 俖(&丅,侢+偳,下,偲){万.push(丳.丆);}let mut 俣=K::new();僈(&丅,&mut 俣);万.push(俣);let
mut 丨=仠{丁:乽,乽:true,丑:乐{亄:側,..self.丑},亥:0,仫:仝::default(),仈:None,体:false,乍:None,仧:(0,0),};万.push(丨.伹(&丅,&[],&[],true).丆);万.retain(|丆|!丆.is_empty());万}fn
侽(&self,丩:&I)->K<乺>{self.仇(丩).into_iter().map(|丆|{let 伋=self.丛(&伳(丩,&丆));乺{丆,伋}}).collect()}fn 亦(&mut self,争:&I,亗:&丹,丙:&[乺])->P<亭>{let mut 个=争.clone();if!佮(&mut
个,亗.丆())||self.係(&个){return None;}self.亥+=1;let 乮=self.伹(&个,丙,&[],false);let mut 丆=亗.丆().to_vec();丆.extend_from_slice(&乮.丆);Some(亭{丆,丩:乮.丩,first:Some(乻(亗.丆())),丐:None,})}fn
休(&self,与:&亭,丙:&[乺])->C{let 丠=self.位(&与.丩,丙,C::MIN);match&与.丐{Some(丐)if!丐.is_empty()=>丠.min(self.位(&与.丩,丐,C::MIN)),_=>丠,}}}impl 仠{fn 傰(&mut self,丣:&[亭],乯:&[P<C>],丙:&[乺],(书,乿):(P<F>,F),丑:乐,举:&mut
乹,)->P<F>{let 书=书?;let 儁=|丈:F|乯[丈].unwrap_or(C::MIN);let mut 乃:K<F> =(0..丣.len()).collect();乃.sort_by_key(|&丈|企(儁(丈)));let mut 亂:K<F> =乃.into_iter().take(乿).collect();if!亂.contains(&书){亂.push(书);}let
mut 亙:K<K<I>> =K::new();for&丈 in&亂{let 与=&丣[丈];let mut 倕=K::new();if 与.丩.丞().is_none(){let mut 乏:K<&[L]> =K::new();let 丐=与.丐.iter().flatten();for 乚 in
丙.iter().chain(丐){if!乏.contains(&乚.丆.as_slice()){乏.push(&乚.丆);倕.push(伳(&与.丩,&乚.丆));}}}亙.push(倕);}let 乱:F=亙.iter().map(K::len).sum();self.仧=(亂.len(),乱);let
mut 乫=乱;let mut 上:P<(C,M,F)> =None;for(也,&丈)in 亂.iter().enumerate(){let mut 乊=if 亙[也].is_empty(){self.休(&丣[丈],丙)}else{C::MAX};for 仓 in&亙[也]{let 丛=self.僓(仓,丑,乫,举);乫-=1;乊=乊.min(丛);}let
乻=(乊,丈==书,企(也));let 佰=上.is_none_or(|(d,t,r)|乻>(d,t,企(r)));if 佰{上=Some((乊,丈==书,也));}}上.map(|(_,_,也)|亂[也])}fn 僓(&self,j:&I,丑:乐,乫:F,举:&mut 乹,)->C{if j.丞().is_some(){return
self.丛(j);}let 事=乫.max(1);let 仱=match 丑.乊{Some(乊)=>{let 乼=乖::now();let 仙=乊.saturating_duration_since(乼).div_f64(事 as 乨);乐{乓:Some(乼+仙.mul_f64(0.6)),中:Some(乼+仙),乊:None,亄:Z::MAX,}}None=>乐{乓:None,中:None,乊:None,亄:(丑.亄/事
as Z).max(1),},};let 两=侕(j,仱,举,None,(None,None));两.丠.unwrap_or_else(||self.丛(j))}}fn 僕(丑:乐,事:Y)->乐{let 乼=乖::now();let 佋=乨::from(事)/100.0;let 丳=|t:乖|乼+t.saturating_duration_since(乼).mul_f64(佋);乐{乓:丑.乓.map(丳),中:丑.中.map(丳),乊:None,亄:(伀::from(丑.亄)*伀::from(事)/100).max(1)as
Z,}}impl 仠{fn 僖(&self,丣:&[亭],乯:&[P<C>],丙:&[乺],(书,乞):(P<F>,伭),(产,举):(乐,&mut 乹),)->P<F>{let 书=书?;let 仳=Duration::from_secs_f64(偗/1e6*佚().min(100.0),);let
产=乐{中:产.中.map(|中|中.checked_sub(仳).unwrap_or(中)),..产};let 亃=if 乞.仓==亁::伪{亁::伪}else{亁::仢};let mut 乃:K<F> =(0..丣.len()).filter(|&丈|丈!=书&&乯[丈].is_some()).collect();乃.sort_by_key(|&丈|企(乯[丈]));let
亂:K<F> =std::iter::once(书).chain(乃).take(乞.亂.max(1)).collect();let mut 亙:K<K<I>> =K::new();for&丈 in&亂{let 与=&丣[丈];let mut 享:K<(C,I)> =K::new();if 与.丩.丞().is_none(){let
mut 乏:K<&[L]> =K::new();let 丐=与.丐.iter().flatten();for 乚 in 丙.iter().chain(丐){if!乏.contains(&乚.丆.as_slice()){乏.push(&乚.丆);let 个=伳(&与.丩,&乚.丆);享.push((self.丛(&个),个));}}}享.sort_by_key(|(伋,_)|*伋);享.truncate(乞.仇.max(1));亙.push(享.into_iter().map(|(_,个)|个).collect());}let
乱:F=亙.iter().map(K::len).sum();let 儧=if 乞.丼{伀::from(产.亄)*倽/100}else{伀::from(产.亄)*伀::from(100-乞.事.min(100))/100};let 僞=Duration::from_secs_f64(健/1e6*佚().min(100.0),);let
傸=(儧/乱.max(1)as 伀).max(1)as Z;let mut 乫=乱;let mut 上:P<(C,M,F)> =None;for(也,&丈)in 亂.iter().enumerate(){let mut 乊=if 亙[也].is_empty(){self.休(&丣[丈],丙)}else{C::MAX};let
俟=|乫:F|match 产.中{Some(中)if 乞.丼=>{中.saturating_duration_since(乖::now()).div_f64(乫.max(1)as 乨)>=僞}_=>true,};let mut 亃=亃;let mut 俋=true;if 乞.丼&&亃==亁::仢&&!亙[也].is_empty()&&!俟(乫){if
乞.仓==亁::侩{亃=亁::伪;}else if 也==0{return None;}else{乫-=亙[也].len();continue;}}for 仓 in&亙[也]{if 产.中.is_some_and(|中|乖::now()>=中){return 上.map(|(_,_,也)|亂[也]);}if
亃==亁::仢&&!俟(乫){俋=false;乫-=1;continue;}let mut 仱=乐{乓:None,中:None,乊:None,亄:傸,};if let Some(中)=产.中{let 乼=乖::now();let 仙=中.saturating_duration_since(乼).div_f64(乫.max(1)as
乨);let 乓=if 亃==亁::仢{0.6}else{0.9};仱.乓=Some(乼+仙.mul_f64(乓));仱.中=Some(乼+仙);仱.亄=Z::MAX;}let 丛=self.僔(仓,亃,仱,举);乫-=1;乊=乊.min(丛);}if!俋{if 也==0{return None;}continue;}let
乻=(乊,丈==书,企(也));let 佰=上.is_none_or(|(d,t,r)|乻>(d,t,企(r)));if 佰{上=Some((乊,丈==书,也));}}上.map(|(_,_,也)|亂[也])}fn 僔(&self,j:&I,亃:亁,丑:乐,举:&mut 乹)->C{if j.丞().is_some(){return
self.丛(j);}match 亃{亁::仢=>{let 两=侕(j,丑,举,None,(None,None));两.丠.unwrap_or_else(||self.丛(j))}亁::伪|亁::侩=>{if 仂(j).is_some(){return 代;}let mut 临=仠{丁:self.丁,乽:false,丑,亥:0,仫:仝::default(),仈:None,体:倘(j),乍:None,仧:(0,0),};let
与=临.伹(j,&[],&[],true);临.位(&与.丩,&[],C::MIN)}}}}fn 俬(丣:&[亭],丩:&I)->P<K<乺>>{丣.iter().find(|p|p.丐.is_some()&&p.丩.儀(丩)).and_then(|p|p.丐.clone())}fn 僺(乌:&[乺],丙:&mut
Vec<乺>)->M{let 乇:K<_> =丙.iter().map(|r|r.丆.clone()).collect();for 乚 in 乌{if 丙.iter().any(|r|r.丆==乚.丆){continue;}丙.push(乚.clone());}丙.sort_by_key(|乚|乚.伋);丙.truncate(偡);丙.iter().map(|r|&r.丆).ne(&乇)}fn
侔(j:&I,丑:乐,举:&mut 乹)->估{倜(j,丑,举,None)}fn 倜(j:&I,丑:乐,举:&mut 乹,乍:P<伂>,)->估{let 値=僐(j.乁());let 乾=(倸!=0&&保(j.乁())&&仂(j).is_none()).then(||儎(j)).filter(|(_,严)|!严.is_empty());let
乔=乾.as_ref().map_or(j,|(个,_)|个);let 個=(偻!=0&&保(j.乁())&&仂(乔).is_none()).then(||儃(乔)).filter(|(_,丄)|!丄.is_empty());let 乔=個.as_ref().map_or(乔,|(个,_)|个);let
俪=(値&&偑!=0&&仂(乔).is_none()).then(||僑(乔)).filter(|(_,严)|!严.is_empty());let 伶=俪.as_ref().map_or(乔,|(个,_)|个);let mut 两=侕(伶,丑,举,乍,(侥,偖));if let Some((_,严))=俪{两.丆.splice(0..0,严);}if
let Some((_,丄))=個{两.丆.splice(0..0,丄);}if let Some((_,严))=乾{两.丆.splice(0..0,严);}if 値&&false{两.丆=儢(j,&两.丆);}两}fn 侕(j:&I,丑:乐,举:&mut 乹,乍:P<伂>,(乊,乞):(P<F>,P<伭>),)->估{let
丁=j.丢();let mut 两=估::default();if j.丞().is_some(){return 两;}if let Some(丆)=仂(j){两.丆=丆;两.丠=Some(代);return 两;}let 丵=|事:乨|match(丑.乓,丑.中){(Some(乓),Some(中))=>Some(乓+(中-乓).mul_f64(事)),_=>None,};if
偆.is_some_and(|丏|j.乁()>=丏){举.丩();}if 举.僳(j){let 丆=举.丏(j,丵(0.4));let 傣=丆.iter().any(|丒|{matches!(丒,L::亇{..}|L::亢{..}|L::于{..})});let 亲=偄&&!傣&&j.乁()>=偅&&j.下(丁)>=偃;if!亲{两.举=true;两.丆=丆;return
两;}举.丩();}let 产=丑;let 丑=乞.filter(|乞|!乞.丼).map_or(丑,|乞|僕(丑,乞.事));let 丵=|事:乨|match(丑.乓,丑.中){(Some(乓),Some(中))=>Some(乓+(中-乓).mul_f64(事)),_=>None,};let mut
临=仠{丁,乽:false,丑:乐{乓:丵(倱),..丑},亥:0,仫:仝::default(),仈:None,体:倘(j),乍,仧:(0,0),};let mut 丙=K::new();let mut 丣:K<亭> =K::new();let mut 伈=K::new();let mut 伾=false;let
mut 亦:K<丹> =K::new();let mut 乔=临.乍.as_ref().filter(|g|g.乔).map(|g|丹::人(g.与.clone()));while 两.佷<做&&(丣.is_empty()||!临.乾()){let 侒=match 乔.take(){Some(亗)=>临.亦(j,&亗,&丙),None=>None,};let
与=if let Some(与)=侒{与}else if 伾{let Some(亗)=亦.pop()else{break;};match 临.亦(j,&亗,&丙){Some(与)=>与,None=>continue,}}else{临.伹(j,&丙,&伈,true)};两.佷+=1;let 倊=丣.iter().any(|p|p.丆==与.丆);let
first=与.first;let 倖=临.乾();let mut 与=与;let mut 俴=false;if!倖&&!倊{let 乌=俬(&丣,&与.丩).unwrap_or_else(||临.侽(&与.丩));俴=僺(&乌,&mut 丙);与.丐=Some(乌);}if!倊{丣.push(与);}if
倖{break;}if!俴&&!伾{match first{Some(first)=>伈.push(first),None=>{伾=true;亦=临.仈.clone().unwrap_or_default();亦.retain(|a|!伈.contains(&乻(a.丆())));let 佒=临.佒(j,j);let
亨=|a:&丹|{临.仫.get(&乻(a.丆())).copied().unwrap_or(C::MIN)};let mut 侌=false;if!侌{亦.sort_by_key(亨);}}}}}let 傺=!临.乾();两.亦=F::from(伾);两.亥=临.亥;两.丙=丙.len();两.丣=丣.len();let
俭=||丑.中.is_some_and(|t|乖::now()>=t);let mut 乯:K<P<C>> =vec![None;丣.len()];for 丈 in(0..丣.len()).rev(){if 丈+1<丣.len()&&俭(){break;}乯[丈]=Some(临.休(&丣[丈],&丙));}let
他=|乯:&[P<C>]|{let mut 上:P<(C,F)> =None;for(丈,丠)in 乯.iter().enumerate().rev(){if let Some(丠)=*丠{if 上.is_none_or(|(亠,_)|丠>亠){上=Some((丠,丈));}}}上};let mut
上=他(&乯);临.丑.乓=丑.中;while let Some((_,丈))=上{if 丣[丈].丐.is_some()||俭(){break;}let 乌=俬(&丣,&丣[丈].丩).unwrap_or_else(||临.侽(&丣[丈].丩));丣[丈].丐=Some(乌);两.俉+=1;乯[丈]=Some(临.休(&丣[丈],&丙));上=他(&乯);}if
let Some(乞)=乞.filter(|乞|!乞.丼||傺){let 书=上.map(|(_,丈)|丈);let 傧=临.僖(&丣,&乯,&丙,(书,乞),(产,举));if let Some(丈)=傧{上=Some((乯[丈].unwrap_or(C::MIN),丈));}}else if let
Some(乿)=乊{let 侒=乖::now();for(丈,丠)in 乯.iter_mut().enumerate(){丠.get_or_insert_with(||临.休(&丣[丈],&丙));}上=他(&乯);let 书=上.map(|(_,丈)|丈);let 佹=临.傰(&丣,&乯,&丙,(书,乿),丑,举);if
let Some(丈)=佹{上=Some((乯[丈].unwrap_or(C::MIN),丈));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乁(),临.仧.0,临.仧.1,J::from(佹.is_some()&&佹!=书),侒.elapsed().as_secs_f64()*1000.0);}两.丠=上.map(|(丠,_)|丠);if
let Some((_,丈))=上{两.倗=临.乍.as_ref().is_some_and(|g|!g.与.is_empty()&&丣[丈].丆.starts_with(&g.与));两.会=临.乍.as_ref().map_or(0,|g|{g.会.iter().filter(|p|p.iter().all(|c|丣[丈].丆.contains(c))).count()});let
mut 乒=j.clone();for&丒 in&丣[丈].丆{if 乒.乆(丒){两.丆.push(丒);}}}两}fn 僲(丑:&dyn Fn(乖,Y)->乐,mut 举:乹,侁:impl BufRead,佊:impl Write,)->Result<(),乜>{let mut 僾=侰::default();习(侁,佊,|仭,亓,丏,乔|match
I::read(仭,亓,亣::佟,丏){Ok(j)=>{let 仰=乍(&j,&mut 僾);let 两=match 仰{Some(乍)=>{倜(&j,丑(乔,丏),&mut 举,Some(乍))}None=>侔(&j,丑(乔,丏),&mut 举),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丏,两.佷,两.亥,两.丙,两.俉,两.亦,J::from(两.倗),两.会,乔.elapsed());傘(&两.丆)}Err(仒)=>{eprintln!("plan: cannot read the input: {}"
,仒);"WAIT".to_string()}},)}#[derive(Default)]struct 侰{儺:BTreeMap<Y,F>,}struct 伂{与:K<L>,僧:M,乔:M,会:K<K<L>>,僦:K<(F,C,C)>,倂:C,}impl 伂{fn 佘(&self,j:&I,一:F)->C{if
self.倂==0{return 0;}let(丷,丨)=(j.丂(一),j.丂(1-一));let mut 乱=0;for&(q,丛,伖)in&self.僦{乱+=if 丷.丌(q){丛}else if 丨.丌(q){-丛}else{伖};}self.倂*乱/4}}fn 乍(j:&I,丙:&mut
侰)->P<伂>{let 乼=j.乁();{return None;}}const 偒:F=8;enum 倯{儷,}struct 傎{一:F,d:[J;O],亳:G,佀:G,乵:倯,儹:M,下:C,}const 倭:乨=45.0;const 值:乨=800.0;const 侶:乨=1.0;const
偺:乨=0.6;fn 丑(乔:乖,丏:Y)->乐{if let Some(亄)=儶("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乐{乓:None,中:None,乊:None,亄,};}let
侔=if 丏==1{侶.min(10.0)}else{侶};let 仹=(佚()*侔).min(100.0);let 僣=if 丏==1{值}else{倭};let 丯=Duration::from_secs_f64(僣/1000.0*仹);let 乊=侥.map(|_|{let 仹=佚().min(100.0);乔+Duration::from_secs_f64(倳/1000.0*仹)});乐{乓:Some(乔+丯.mul_f64(偺)),中:Some(乔+丯),乊,亄:Z::MAX,}}const
偭:F=9;const 偧:亻=亻{且:3,両:1,下:1,丳:2,亳:2,伢:2,丱:6,仜:1,九:0,佯:false,乃:偮,};const 偱:Y=0;const 偮:了=了::佢{亮:8};const 偬:J=J::MAX;const 偩:C=2;const 傊:从=从::価;const 偪:C=18;const
偨:C=0;const 偫:F=32;fn 举()->乹{僬(偫)}fn 僬(乿:F)->乹{let 亞=亼::仡{习:偭,乿,丸:偧,低:偱,};let 丮=偷.iter().map(|&乙|丫{住:偬,亰:偩,佂:偪,伲:偨,..乙}).collect();乹::丽(亞,丮,丫::伱).儴(傊)}fn
main(){let 儐=io::stdin();let 儑=io::stdout();if let Err(仒)=僲(&丑,举(),儐.lock(),儑.lock()){eprintln!("plan: {}",仒);std::process::exit(1);}}const 傋:&str="CG_TIME_SCALE";fn
佚()->乨{僮(儶(傋).ok().as_deref())}fn 僮(丛:P<&str>)->乨{丛.and_then(|亓|亓.trim().parse::<乨>().ok()).filter(|仹|仹.is_finite()&&*仹>0.0).unwrap_or(1.0)}const _:()=assert!(倻==16);const
倻:F=16;const 倰:乨=0.4;const 偢:J=4;#[derive(Clone,Copy)]struct 伆{九:G,俈:G,伓:G,}impl 伆{fn 众(j:&I)->伆{let(a,伊)=俽(j,T[0]);let(b,伽)=俽(j,T[1]);let 乱=a[T[1]];let
僗=伊[T[1]];let mut 乛=伆{九:G::Q,俈:G::Q,伓:G::Q,};for q in j.map().丕.iter(){if 伊[q]==J::MAX||伽[q]==J::MAX{continue;}if 伊[q].abs_diff(伽[q])<=1{乛.俈.並(q);}if 伊[q].abs_diff(伽[q])<=偢{乛.伓.並(q);}let
僨=伦::from(伊[q])+伦::from(伽[q])==伦::from(僗);if 乱>0.0&&僨&&q!=T[0]&&q!=T[1]&&a[q]*b[q]/乱>=倰{乛.九.並(q);}}乛}fn 佇(&self)->G{self.九&self.伓}}fn 儓(j:&I,儌:G)->[J;O]{let
丕=j.map().丕;let mut 万=[J::MAX;O];let mut 互=儌&丕;let mut 仰=互;let mut 业=0u8;while!仰.is_empty(){for q in 仰.iter(){万[q]=业;}let 丅=(仰.专()&丕).丗(互);互|=丅;仰=丅;业=业.saturating_add(1);}万}fn
俽(j:&I,不:F)->([乨;O],[J;O]){let 乑=儓(j,G::q(不));let mut 乃:K<F> =j.map().丕.iter().filter(|&c|乑[c]!=J::MAX).collect();乃.sort_by_key(|&c|乑[c]);let mut 东=[0.0;O];东[不]=1.0;for
q in 乃{if q==不{continue;}let 乣=G::q(q).专()&j.map().丕;东[q]=乣.iter().filter(|&n|乑[n]!=J::MAX&&乑[n]+1==乑[q]).map(|n|东[n]).sum();}(东,乑)}const U:F=12;const
O:F=U*U;const 亏:F=4*U;const 交:Z=(1<<亏)-1;const 伨:Z=1|1<<12|1<<24|1<<36;const 你:Z=伨<<11;const 侳:Z=(1<<U)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Z;3]);impl
G{const Q:G=G([0;3]);const 倩:G=G([交;3]);#[inline]fn q(q:F)->G{let mut 么=G::Q;么.並(q);么}#[inline]fn 丌(self,q:F)->M{(self.0[q/亏]>>(q%亏))&1!=0}#[inline]fn
並(&mut self,q:F){self.0[q/亏]|=1<<(q%亏);}#[inline]fn clear(&mut self,q:F){self.0[q/亏]&=!(1<<(q%亏));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
伣(self)->[Z;3]{self.0}#[inline]fn count(self)->Y{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 丗(self,丝:G)->G{G([self.0[0]&!丝.0[0],self.0[1]&!丝.0[1],self.0[2]&!丝.0[2],])}#[inline]fn
iter(self)->佞{佞{侄:self.0,丵:0,}}#[inline]fn 佑(self)->G{let[a,b,c]=self.0;G([(a>>U)|((b&侳)<<(亏-U)),(b>>U)|((c&侳)<<(亏-U)),c>>U,])}#[inline]fn 佐(self)->G{let[a,b,c]=self.0;G([(a<<U)&交,((b<<U)&交)|(a>>(亏-U)),((c<<U)&交)|(b>>(亏-U)),])}#[inline]fn
倍(self)->G{let[a,b,c]=self.0;G([(a>>1)&!你&交,(b>>1)&!你&交,(c>>1)&!你&交,])}#[inline]fn 倎(self)->G{let[a,b,c]=self.0;G([(a<<1)&!伨&交,(b<<1)&!伨&交,(c<<1)&!伨&交,])}#[inline]fn
专(self)->G{let l=self;l.佑()|l.佐()|l.倍()|l.倎()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丝:G)->G{G([self.0[0]&丝.0[0],self.0[1]&丝.0[1],self.0[2]&丝.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丝:G)->G{G([self.0[0]|丝.0[0],self.0[1]|丝.0[1],self.0[2]|丝.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丝:G){*self=*self|丝;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::倩.丗(self)}}struct 佞{侄:[Z;3],丵:F,}impl Iterator for 佞{type Item=F;#[inline]fn
next(&mut self)->P<F>{let l=self;while l.丵<3{let 但=l.侄[l.丵];if 但!=0{l.侄[l.丵]=但&(但-1);return Some(l.丵*亏+但.trailing_zeros()as F);}l.丵+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{五{丟:Y,x:J,y:J},亇{七:J,x:J,y:J},亢{x:J,y:J},于{x:J,y:J},}impl L{fn 儠(&self)->乜{match*self{L::五{丟,x,y}=>format!("MOVE {} {x} {y}",丟),L::亇{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亢{x,y}=>format!("BUILD MINE {x} {y}"),L::于{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
傘(丆:&[L])->乜{if 丆.is_empty(){return "WAIT".to_string();}let mut 为=乜::with_capacity(16*丆.len());for(丈,丒)in 丆.iter().enumerate(){if 丈>0{为.push(';');}为.push_str(&丒.儠());}为}#[derive(Clone,Copy,PartialEq,Default)]enum
亣{侹,儸,傕,#[default]佟,}impl 亣{fn 亚(self)->J{match self{亣::侹=>1,_=>3,}}fn 伴(self)->M{matches!(self,亣::傕|亣::佟)}fn 伇(self)->M{self==亣::佟}}const 井:J=J::MAX;struct
京{乧:G,丕:G,丧:G,之:Box<[J]>,专:[[[J;4];O];2],}thread_local!{static 偕:RefCell<P<Arc<京>>> =const{RefCell::new(None)};}impl 京{fn 儈(乧:G,丧:G)->Arc<京>{偕.with(|亴|{let
mut 亴=亴.borrow_mut();if let Some(仲)=亴.as_ref(){if 仲.乧==乧&&仲.丧==丧{return Arc::clone(仲);}}let 仲=Arc::new(京::伸(乧,丧));*亴=Some(Arc::clone(&仲));仲})}fn 伸(乧:G,丧:G)->京{let
丕=!乧;const 偼:[[(伥,伥);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 专=[[[井;4];O];2];for(一,主)in 偼.iter().enumerate(){for q in
丕.iter(){let(x,y)=((q%U)as 伥,(q/U)as 伥);let mut 东=0;for&(傴,債)in 主{let(俶,俷)=(x+傴,y+債);if(0..U as 伥).contains(&俶)&&(0..U as 伥).contains(&俷){let 丅=俷 as F*U+俶
as F;if 丕.丌(丅){专[一][q][东]=丅 as J;东+=1;}}}}}let mut 之=vec![井;O*O].into_boxed_slice();let mut 例=[0u8;O];for 不 in 丕.iter(){let 仉=&mut 之[不*O..(不+1)*O];仉[不]=0;例[0]=不
as J;let(mut 佾,mut 侓)=(0,1);while 佾<侓{let q=例[佾]as F;佾+=1;for&丅 in&专[0][q]{if 丅!=井&&仉[丅 as F]==井{仉[丅 as F]=仉[q]+1;例[侓]=丅;侓+=1;}}}}京{乧,丕,丧,之,专,}}#[inline]fn
之(&self,不:F,乕:F)->J{self.之[不*O+乕]}}const 偠:Y=100;const 亡:C=15;const 傐:[C;3]=[1,4,20];const T:[F;2]=[0,O-1];#[derive(Clone,Copy,PartialEq)]enum 乸{亖(F),侧,}#[derive(PartialEq)]enum
亀{佨,佧,伮,}#[derive(Clone)]struct I{map:Arc<京>,丶:亣,丐:[G;2],丂:[G;2],丷:G,乲:G,丄:[G;2],七:[G;3],亪:G,仌:[Y;O],下:[C;2],両:[C;2],丢:F,乁:Y,仄:Y,丞:P<乸>,仔:M,}impl I{fn
儀(&self,丝:&I)->M{let l=self;Arc::ptr_eq(&l.map,&丝.map)&&l.丶==丝.丶&&l.丐==丝.丐&&l.丂==丝.丂&&l.丷==丝.丷&&l.乲==丝.乲&&l.丄==丝.丄&&l.七==丝.七&&l.亪==丝.亪&&l.仌==丝.仌&&l.下==丝.下&&l.両==丝.両&&l.丢==丝.丢&&l.乁==丝.乁&&l.仄==丝.仄&&l.丞==丝.丞}}fn
俤(mut 乭:G,丐:G)->G{loop{let 丅=(乭|乭.专())&丐;if 丅==乭{return 乭;}乭=丅;}}fn 亐(丐:G,们:F)->G{if!丐.丌(们){return G::Q;}let mut 乭=G::q(们);loop{let 丅=(乭|乭.专())&丐;if 丅==乭{return
乭;}乭=丅;}}impl I{fn 丢(&self)->F{self.丢}fn 乁(&self)->Y{self.乁}fn 丞(&self)->P<乸>{self.丞}fn 丶(&self)->亣{self.丶}fn 仵(&self,一:F)->C{let l=self;let 丄=l.丄[一];l.下[一]+10*C::from((丄&l.七[0]).count())+20*C::from((丄&l.七[1]).count())+30*C::from((丄&l.七[2]).count())}fn
下(&self,一:F)->C{self.下[一]}fn 両(&self,一:F)->C{self.両[一]}fn 侚(&self,一:F)->F{self.丄[一].count()as F}fn map(&self)->&京{&self.map}fn 丘(&self,一:F)->G{self.丐[一]}fn
丂(&self,一:F)->G{self.丂[一]}fn 丄(&self,一:F)->G{self.丄[一]}fn 仚(&self,q:F)->P<(Y,J)>{let l=self;(l.丄[0]|l.丄[1]).丌(q).then(||(l.仌[q],l.侃(q)))}fn 些(&self)->G{self.丄[self.丢]&self.亪}fn
严(&self)->G{self.丷}fn 乳(&self)->G{self.乲}fn 儩(&self,q:F)->P<J>{(q<O&&(self.丄[0]|self.丄[1]).丌(q)).then(||self.侃(q))}fn 仛(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
儏(&mut self,一:F){let l=self;if l.仔{debug_assert_eq!(l.丂,[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])]);}else{l.丂=[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])];l.仔=true;}let 傭=l.丄[一].丗(l.丂[一]);l.侎(傭);l.俍();l.下[一]+=l.両[一];if
l.下[一]<0{l.下[一]=0;l.侎(l.丄[一]);}l.亪|=l.丄[一];}fn 俍(&mut self){for 一 in 0..2{self.俌(一);}}fn 俌(&mut self,一:F){let l=self;let 丂=l.丂[一];let 丄=丂&l.丄[一];let mut
両=C::from(丂.count())+4*C::from((丂&l.丷).count());for(七,儫)in 傐.iter().enumerate(){両-=儫*C::from((丄&l.七[七]).count());}l.両[一]=両;}fn 伎(&mut self){let l=self;if
l.丞.is_some(){return;}if l.丢==1{if l.乁>=偠{l.丞=Some(match l.仵(0).cmp(&l.仵(1)){依=>乸::亖(0),侞=>乸::亖(1),侜=>乸::侧,});return;}l.乁+=1;}l.丢=1-l.丢;l.儏(l.丢);}fn 侊(&mut
self,丆:&[L]){let l=self;if l.丞.is_some(){return;}let 佻=l.仄;for&丒 in 丆{if l.傳(丒,佻){continue;}l.乆(丒);if l.丞.is_some(){return;}}l.伎();}fn 傳(&self,丒:L,佻:Y)->M{let
l=self;match 丒{L::五{丟,x,y}=>{l.以(x,y).is_none()||丟>=佻||l.俞(l.丢,丟).is_none()}L::亇{七,x,y}=>{l.以(x,y).is_none()||七==0||七>l.丶.亚()}L::亢{x,y}|L::于{x,y}=>{l.以(x,y).is_none()}}}#[inline]fn
以(&self,x:J,y:J)->P<F>{let(x,y)=(F::from(x),F::from(y));(x<U&&y<U&&!self.map.乧.丌(y*U+x)).then_some(y*U+x)}fn 俞(&self,一:F,丟:Y)->P<F>{self.丄[一].iter().find(|&q|self.仌[q]==丟)}#[inline]fn
侃(&self,q:F)->J{if self.七[0].丌(q){1}else if self.七[1].丌(q){2}else{3}}fn 傞(&self,乽:F)->G{let 乳=self.乲&self.丐[乽];let 丂=self.丂[乽];乳|(丂&(丂&乳).专())}fn 乗(&self,一:F,七:J)->G{let
l=self;debug_assert!((1..=3).contains(&七));let 乽=1-一;let 丄=l.丄[0]|l.丄[1];let 傹=l.仑();let 儨=match 七{1 if l.丶==亣::侹=>l.七[1]|l.七[2],1=>丄,2=>l.七[1]|l.七[2],_=>G::Q,};let
乗=傹|l.丐[乽].丗(儨);if 七<3{乗.丗(l.傞(乽))}else{乗}}fn 仕(&self,一:F)->G{self.丂[一]|self.丂[一].专()}fn 仑(&self)->G{let l=self;let 丄=l.丄[0]|l.丄[1];let 僎=G::q(T[0])|G::q(T[1]);l.map.丕.丗(丄|l.丷|l.乲|僎)}fn
乆(&mut self,丒:L)->M{let l=self;if l.丞.is_some(){return false;}let 一=l.丢;let 亿=match 丒{L::亇{七,x,y}=>l.儣(一,七,x,y),L::五{丟,x,y}=>l.僡(一,丟,x,y),L::亢{x,y}=>l.伸(一,true,x,y),L::于{x,y}=>l.伸(一,false,x,y),};let
Some(亿)=亿 else{return false;};match 亿{亀::佨=>{}亀::佧 if l.仔=>{l.丂[一]=俤(l.丂[一],l.丐[一]);}亀::伮 if l.仔=>{l.丂[一]=俤(l.丂[一],l.丐[一]);l.丂[1-一]=亐(l.丐[1-一],T[1-一]);}亀::佧=>l.丂[一]=亐(l.丐[一],T[一]),亀::伮=>{l.丂=[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])];}}debug_assert!(!l.仔||l.丂==[亐(l.丐[0],T[0]),亐(l.丐[1],T[1])]);if
亿==亀::伮{l.俍();}else{l.俌(一);}if!l.丐[0].丌(T[0]){l.丞=Some(乸::亖(1));}else if!l.丐[1].丌(T[1]){l.丞=Some(乸::亖(0));}true}fn 侎(&mut self,且:G){let l=self;l.丄[0]=l.丄[0].丗(且);l.丄[1]=l.丄[1].丗(且);for
七 in&mut l.七{*七=七.丗(且);}l.亪=l.亪.丗(且);}fn 倚(&mut self,一:F,q:F)->亀{let l=self;l.侎(G::q(q));l.丷.clear(q);l.乲.clear(q);let 乽=1-一;if l.丐[乽].丌(q){l.丐[乽].clear(q);l.丐[一].並(q);亀::伮}else
if l.丐[一].丌(q){亀::佨}else{l.丐[一].並(q);亀::佧}}fn 儣(&mut self,一:F,七:J,x:J,y:J)->P<亀>{let l=self;if 七==0||七>l.丶.亚(){return None;}let q=l.以(x,y)?;let 三=10*C::from(七);if
l.下[一]<三||!l.仕(一).丌(q)||!l.乗(一,七).丌(q){return None;}let 亿=l.倚(一,q);l.俾(一,七,q,l.仄);l.仄=l.仄.saturating_add(1);l.下[一]-=三;Some(亿)}fn 俾(&mut self,一:F,七:J,q:F,丟:Y){self.丄[一].並(q);self.七[F::from(七)-1].並(q);self.仌[q]=丟;}fn
僡(&mut self,一:F,丟:Y,x:J,y:J)->P<亀>{let l=self;let 世=l.以(x,y)?;let 不=l.俞(一,丟)?;if!l.亪.丌(不){return None;}let 七=l.侃(不);let 丰=l.乗(一,七);let 乣=l.map.专[一][不];if
乣.contains(&(世 as J))&&!丰.丌(世){return None;}let mut 上=l.map.之(不,世);let mut 伌=None;for&丅 in 乣.iter().take_while(|&&丅|丅!=井){let 丅=F::from(丅);let 之=l.map.之(丅,世);if
之<上&&丰.丌(丅){上=之;伌=Some(丅);}}let 伌=伌?;let 亿=l.倚(一,伌);l.丄[一].clear(不);l.七[F::from(七)-1].clear(不);l.亪.clear(不);l.俾(一,七,伌,丟);Some(亿)}fn 伸(&mut self,一:F,丷:M,x:J,y:J)->P<亀>{let
l=self;let 佬=if 丷{l.丶.伴()}else{l.丶.伇()};let q=l.以(x,y)?;let 僩=l.map.丧.丌(q);if!佬||l.下[一]<亡||僩!=丷||!l.丐[一].丌(q)||!l.仕(一).丌(q)||!l.仑().丌(q){return None;}if
丷{l.丷.並(q);}else{l.乲.並(q);}l.下[一]-=亡;Some(亀::佨)}}const 停:C=1000000000;const 佣:C=0;const 偤:C=1;const 傌:C=2;impl I{fn read(仭:&str,丏:&str,丶:亣,乁:Y,)->Result<I,乜>{let
mut 丧=K::new();let mut 乂=仭.lines();let 东=佸(&mut 乂,"mine spot count")?;for _ in 0..东{let[x,y]=亵(件(&mut 乂,"a mine spot")?,"a mine spot")?;丧.push((伻(x)?,伻(y)?));}俚(乂,"the initial input")?;let
mut 乂=丏.lines();let mut 使=[0i64;4];for(丛,乡)in 使.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侉]=亵(件(&mut 乂,乡)?,乡)?;if 侉.abs()>停{return
Err(format!("{}: {} is out of range",乡,侉));}*丛=侉;}let mut 乧=G::Q;let mut 且=[G::Q;2];let mut 丂=[G::Q;2];for y in 0..U{let 仉=件(&mut 乂,"a map row")?.trim();if
仉.len()!=U{return Err(format!("map row {y} is not {} characters: {:?}",U,仉));}for(x,伟)in 仉.bytes().enumerate(){let q=y*U+x;match 伟{b'#'=>乧.並(q),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
乷=F::from(伟==b'X'||伟==b'x');且[乷].並(q);if 伟.is_ascii_uppercase(){丂[乷].並(q);}}_=>{return Err(format!("map row {y} has {:?} at {x}",伟 as char))}}}}let 傢=佸(&mut
乂,"building count")?;let mut 予=K::new();for _ in 0..傢{let 亵=亵(件(&mut 乂,"a building")?,"a building")?;予.push(亵);}let 侚=佸(&mut 乂,"unit count")?;let mut 丄=K::new();for
_ in 0..侚{let 亵=亵(件(&mut 乂,"a unit")?,"a unit")?;丄.push(亵);}俚(乂,"the turn's input")?;let 俹=予.iter().find(|促|促[0]==0&&促[1]==佣).ok_or("the bot's own HQ is not among the buildings")?;let
俨=佳(俹[2],俹[3],乧)?;let 一=T.iter().position(|&们|们==俨).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",俨))?;let mut 倏=G::Q;for(x,y)in 丧{if
乧.丌(y*U+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}倏.並(y*U+x);}let 佪=|乷:F|if 乷==0{一}else{1-一};let mut j=I{map:京::儈(乧,倏),丶,丐:[G::Q;2],丂:[G::Q;2],丷:G::Q,乲:G::Q,丄:[G::Q;2],七:[G::Q;3],亪:G::Q,仌:[0;O],下:[0;2],両:[0;2],丢:一,乁,仄:1,丞:None,仔:false,};for
乷 in 0..2{let 亝=佪(乷);j.丐[亝]=且[乷];j.丂[亝]=丂[乷];j.下[亝]=使[2*乷];j.両[亝]=使[2*乷+1];}let mut 俸=G::Q;for[亝,亃,x,y]in 予{let 乷=倄(亝)?;let q=佳(x,y,乧)?;if!且[乷].丌(q){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 俸.丌(q){return Err(format!("two buildings at ({x}, {y})"));}俸.並(q);match 亃{佣 if q==T[佪(乷)]=>{}佣=>{return
Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}偤=>j.丷.並(q),傌=>j.乲.並(q),_=>return Err(format!("unknown building type {}",亃)),}}let mut 乏=G::Q;let
mut 佅=0u32;for[亝,丟,七,x,y]in 丄{let 乷=倄(亝)?;let q=佳(x,y,乧)?;if!且[乷].丌(q){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if 乏.丌(q){return
Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 丟=Y::try_from(丟).map_err(|_|format!("unit id {} is out of range",丟))?;if
乏.iter().any(|丝|j.仌[丝]==丟){return Err(format!("two units have id {}",丟));}乏.並(q);j.丄[佪(乷)].並(q);j.七[七 as F-1].並(q);j.仌[q]=丟;佅=佅.max(丟);}if!乏.is_empty(){j.仄=佅.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佅))?;}j.亪=j.丄[一];j.仔=j.丂==[亐(j.丐[0],T[0]),亐(j.丐[1],T[1])];Ok(j)}}fn
件<'a>(乂:&mut Lines<'a>,乡:&str)->Result<&'a str,乜>{乂.next().ok_or_else(||format!("the text ends before {}",乡))}fn 俚(mut 乂:Lines<'_>,乡:&str)->Result<(),乜>{match
乂.find(|为|!为.trim().is_empty()){Some(为)=>Err(format!("extra text after the end of {}: {:?}",乡,为)),None=>Ok(()),}}fn 亵<const N:F>(为:&str,乡:&str)->Result<[C;N],乜>{let
mut 伣=为.split_whitespace();let mut 倡=[0i64;N];for 丛 in&mut 倡{let 仾=伣.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乡,为))?;*丛=仾.parse().map_err(|_|format!("{}: {:?} is not an integer",乡,仾))?;}if
伣.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乡,为));}Ok(倡)}fn 佸(乂:&mut Lines<'_>,乡:&str)->Result<F,乜>{let[东]=亵(件(乂,乡)?,乡)?;F::try_from(东).ok().filter(|&东|东<=O).ok_or_else(||format!("{}: {} is out of range",乡,东))}fn
伻(丛:C)->Result<F,乜>{F::try_from(丛).ok().filter(|&丛|丛<U).ok_or_else(||format!("coordinate {} is off the map",丛))}fn 佳(x:C,y:C,乧:G)->Result<F,乜>{let q=伻(y)?*U+伻(x)?;if
乧.丌(q){return Err(format!("({x}, {y}) is a void cell"));}Ok(q)}fn 倄(亝:C)->Result<F,乜>{match 亝{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亝)),}}const
偈:C=15;const 偦:C=6;const 侷:C=10;const 偶:J=3;const 傅:M=false;const 偍:C=0;const fn 佃(一:F)->F{if 一==0{1}else{O-2}}const fn 侗(乶:M,q:F)->F{if 乶{O-1-q}else{q}}fn
儝(乶:M,且:G)->K<F>{let mut 万:K<F> =且.iter().collect();if 乶{万.reverse();}万}#[derive(Clone,Copy)]struct 丫{乎:C,伺:C,俐:J,侀:C,佂:C,俱:C,住:J,俏:C,俎:C,伲:C,仪:C,仺:C,久:C,仮:C,介:C,亰:C,佖:M,佈:M,佃:C,}impl
丫{const fn 乶(&self,一:F)->M{if 一==1{self.佖}else{self.佈}}const 伱:丫=丫{乎:3,伺:2,俐:12,侀:4,佂:偈,俱:偦,住:偶,俏:2,俎:2,伲:0,仪:0,仺:0,久:0,仮:0,介:0,亰:0,佖:傅,佈:false,佃:偍,};const
fn 儳(self,仪:C,仺:C,久:C)->丫{丫{仪,仺,久,..self}}const fn 儲(self,仮:C,介:C)->丫{丫{仮,介,..self}}}fn 伤(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 乤(j:&I,不:G)->[J;O]{let mut
乑=[J::MAX;O];let 丕=j.map().丕;let mut 乘=不&丕;let mut 乏=乘;let mut d=0u8;while!乘.is_empty(){for q in 乘.iter(){乑[q]=d;}let 丅=(乘.专()&丕).丗(乏);乏|=丅;乘=丅;d=d.saturating_add(1);}乑}fn
僄(j:&I)->J{let 乑=乤(j,j.丘(0));j.丘(1).iter().map(|q|乑[q]).min().unwrap_or(J::MAX)}struct 亽<'a>{乙:&'a 丫,丁:F,丨:[J;O],任:[J;O],丼:G,买:G,丬:G,丧:G,丄:G,}impl 亽<'_>{fn
丽<'a>(j:&I,乙:&'a 丫)->亽<'a>{let 丁=j.丢();let 丷=乤(j,j.丘(丁));let 丨=乤(j,j.丘(1-丁));let 任=乤(j,G::q(T[1-丁]));let 丼=j.map().丕.丗(j.丘(0)|j.丘(1));let mut 买=G::Q;for
q in 丼.iter(){if 丷[q]<=丨[q]{买.並(q);}}亽{乙,丁,丨,任,丼,买,丬:j.丘(丁),丧:j.map().丧,丄:j.丄(丁),}}fn 丛(&self,q:F)->C{let l=self;let p=l.乙;let 乎=C::from((G::q(q).专()&l.丼).count());let
亮=p.俐;let 伺=C::from(亮)-C::from(l.丨[q].min(亮));let 们=if p.侀>0{C::from(l.任[q].min(30))/p.侀}else{0};let 丐=C::from((G::q(q).专()&l.丬).count());let 为=if 丐<=1{p.仺}else{0};let
久=if l.丧.丌(q){p.久}else{0};let 久=if q==佃(l.丁)&&l.丧.丌(q){久+p.佃}else{久};let 佔=if 乎==0{p.仮}else{0};let 介=p.介*(22-C::from(l.任[q].min(22)));let 亰=p.亰*C::from((G::q(q).专()&l.丄).count());p.乎*乎+p.伺*伺-们+p.仪*丐-为+久-佔+介-亰}fn
上(&self,且:G)->P<F>{let 儘=self.乙.乶(self.丁);且.iter().max_by_key(|&q|(self.丛(q),企(侗(儘,q))))}fn 佶(&mut self,q:F){let l=self;l.丼.clear(q);l.买.clear(q);l.丬.並(q);l.丄.並(q);}}fn
伛(j:&mut I,丒:L,万:&mut Vec<L>)->M{let 侺=j.乆(丒);if 侺{万.push(丒);}侺}fn 业(j:&mut I,不:F,乕:F,万:&mut Vec<L>)->M{let Some((丟,_))=j.仚(不)else{return false;};let(x,y)=伤(乕);伛(j,L::五{丟,x,y},万)}fn
優(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-侷}#[derive(Clone,Copy)]enum 乴{伄,亹{严:J,丄:J},}fn 侘(j:&I,乙:&丫,亾:乴)->K<L>{let mut 乒=j.clone();let
mut 丏=亽::丽(j,乙);let mut 万=K::new();亜(&mut 乒,&mut 丏,&mut 万);match 亾{乴::伄=>僶(&mut 乒,&mut 丏,&mut 万),乴::亹{严,丄}=>{傿(&mut 乒,&mut 丏,严,丄,&mut 万)}}万}fn 亜(j:&mut
I,丏:&mut 亽<'_>,万:&mut Vec<L>){let 丁=丏.丁;let mut 亲:K<F> =K::new();loop{let 丰=j.乗(丁,1);let mut 他:P<(Y,F)> =None;for 不 in 儝(丏.乙.乶(丁),j.些()){if 亲.contains(&不){continue;}let
亶=(G::q(不).专()&丏.丼&丰).count();if 亶==0{亲.push(不);}else if 他.is_none_or(|(n,_)|亶<n){他=Some((亶,不));}}let Some((_,不))=他 else{break;};丏.丄.clear(不);match 丏.上(G::q(不).专()&丏.丼&丰){Some(乕)if
业(j,不,乕,万)=>丏.佶(乕),_=>{丏.丄.並(不);亲.push(不);}}}for 不 in 亲{if!j.些().丌(不){continue;}let 世=[丏.买,丏.丼].into_iter().find_map(|且|{且.iter().min_by_key(|&q|{(j.map().之(不,q),侗(丏.乙.乶(丁),q),)})});if
let Some(世)=世{业(j,不,世,万);}}}fn 僶(j:&mut I,丏:&mut 亽<'_>,万:&mut Vec<L>){let 丁=丏.丁;let p=丏.乙;let h=(p.佂-C::from(j.乁())).max(p.俱);let 儞=(C::from(僄(j))-p.俏).max(0)/p.俎.max(1)+p.伲;loop{let
下=j.下(丁);let 丄=j.侚(丁)as C;let 仙=C::from(丏.买.count());let q=丏.上(j.仕(丁)&丏.丼&j.乗(丁,1));let 倠=優(h,(仙/(丄+1)).min(儞));let 俇=q.is_some()&&下>=侷&&倠>0;let 俲=4*h-亡;let
久=俳(j,丏);let 傥=久.is_some()&&下>=亡&&俲>0;if 傥&&(!俇||俲>=倠){let(x,y)=伤(久.unwrap_or_default());if 伛(j,L::亢{x,y},万){continue;}break;}let Some(q)=q.filter(|_|俇)else{break;};let(x,y)=伤(q);if!伛(j,L::亇{七:1,x,y},万){break;}丏.佶(q);}}fn
俳(j:&I,丏:&亽<'_>)->P<F>{let 丁=丏.丁;(j.map().丧&j.丂(丁)&j.仑()).iter().filter(|&久|丏.丨[久]>丏.乙.住).min_by_key(|&久|{(j.map().之(T[丁],久),侗(丏.乙.乶(丁),久),)})}fn 傿(j:&mut
I,丏:&mut 亽<'_>,严:J,丄:J,万:&mut Vec<L>,){let 丁=丏.丁;for _ in 0..严{let Some(久)=俳(j,丏)else{break;};let(x,y)=伤(久);if!伛(j,L::亢{x,y},万){break;}}for _ in 0..丄{let
Some(q)=丏.上(j.仕(丁)&丏.丼&j.乗(丁,1))else{break;};let(x,y)=伤(q);if!伛(j,L::亇{七:1,x,y},万){break;}丏.佶(q);}}fn 互(j:&I)->M{if j.丞().is_some(){return false;}let 丁=j.丢();let
下=j.下(丁);let 丱=仟::丽(j,丁,true);j.丘(1-丁).iter().any(|q|丱.三[q]<=下)}#[derive(Clone,Copy)]struct 丿{二:J,亾:乴,}const 侟:J=J::MAX;const 倮:[乴;8]=[乴::伄,乴::亹{严:0,丄:0},乴::亹{严:0,丄:1},乴::亹{严:0,丄:2},乴::亹{严:0,丄:侟,},乴::亹{严:1,丄:0},乴::亹{严:1,丄:1},乴::亹{严:1,丄:侟,},];struct
侤<'a>{丮:&'a[丫],伔:丫,乮:丿,亱:P<乖>,億:伅,}impl 侤<'_>{fn 乙(&self,业:丿)->&丫{&self.丮[F::from(业.二)%self.丮.len()]}fn 丆(&self,j:&I,业:丿)->K<L>{侘(j,self.乙(业),业.亾)}}fn
侏(j:&I,丁:F)->Z{let mut hash:Z=0xcbf29ce484222325;let mut 侅=|仾:Z|hash=(hash^仾).wrapping_mul(0x0100000001b3);for(儙,么)in[j.丘(丁),j.丄(丁),j.严()].into_iter().enumerate(){for
q in 么.iter(){侅(((儙 as Z)<<8)|q as Z);}侅(0xff);}侅(j.下(丁)as Z);hash}enum 亼{仡{习:F,乿:F,丸:亻,低:Y,},}enum 从{侱,価,}struct 乹{亞:亼,丮:K<丫>,伔:丫,与:K<丿>,伿:K<Z>,仸:F,丣:Y,伡:从,仅:M,}impl
乹{fn 丽(亞:亼,丮:K<丫>,伔:丫)->乹{乹{亞,丮,伔,与:K::new(),伿:K::new(),仸:0,丣:0,伡:从::侱,仅:false,}}fn 儴(mut self,伡:从)->乹{self.伡=伡;self}fn 僳(&mut self,j:&I)->M{let l=self;let
儊=matches!(l.亞,亼::仡{..});let 僵=!儊&&l.丣>0&&l.仸>=l.伿.len();if!l.仅&&(僵||互(j)){l.仅=true;}!l.仅}fn 丩(&mut self){self.仅=true;}fn 丏(&mut self,j:&I,亱:P<乖>)->K<L>{let
l=self;if l.丣==0&&matches!(l.亞,亼::仡{..}){let 丁=j.丢();let 備=match l.伡{从::侱=>false,从::価=>丁==1,};if 備{let 乶=僠(j,丁);for 乙 in l.丮.iter_mut(){if 丁==1{乙.佖=乶;}else{乙.佈=乶;}}}}let
俕=侤{丮:&l.丮,伔:l.伔,乮:丿{二:0,亾:乴::伄,},亱,億:伅::倴,};let 丁=j.丢();let 僪=l.伿.get(l.仸)==Some(&侏(j,丁));let 傾=matches!(l.亞,亼::仡{低,..}if 低>0&&j.乁()>=低);if!僪||傾{let first=l.丣==0;l.与=match
l.亞{亼::仡{习,乿,丸,..}=>{let 丸=&丸;let 乮=偵;let mut 主=与(j,&l.丮,乮,习,乿,亱,丸,);主.resize(习,乮);主}};l.伿=match l.亞{亼::仡{..}=>儋(j,&l.丮,&l.与),};l.仸=0;l.丣+=1;}let 业=l.与.get(l.仸).copied().unwrap_or(俕.乮);l.仸+=1;俕.丆(j,业)}}fn
儋(j:&I,丮:&[丫],与:&[丿])->K<Z>{let 丁=j.丢();let mut 俫=K::with_capacity(与.len());let mut 亟=j.clone();for&业 in 与{if 亟.丞().is_some(){break;}俫.push(侏(&亟,丁));亟=佫(&亟,&丆(&亟,丮,业));}俫}const
傍:C=3;struct 伅{习:C,}impl 伅{const 倴:伅=伅{习:傍};}fn 主(j:&I,不:G)->[J;O]{let 丕=j.map().丕;let mut 乑=[J::MAX;O];let mut 乘=不&丕;let mut 乏=乘;let mut d=0u8;while!乘.is_empty(){for
q in 乘.iter(){乑[q]=d;}let 丅=(乘.专()&丕).丗(乏);乏|=丅;乘=丅;d=d.saturating_add(1);}乑}fn 儭(j:&I,一:F)->C{let 丬=主(j,j.丂(一));let 丨=主(j,j.丂(1-一));j.map().丕.iter().map(|q|match
丬[q].cmp(&丨[q]){_ if 丬[q]==J::MAX=>0,侞=>2,侜=>1,依=>0,}).sum()}const 偷:[丫;27]=丮();const 偵:丿=丿{二:16,亾:乴::伄,};const fn 丮()->[丫;27]{let 仪=[0,2,4];let 仺=[0,3,6];let
介=[0,1,2];let mut 万=[丫::伱;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 仮=if g>0||t>0{4}else{0};万[i]=丫::伱.儳(仪[g],仺[t],0).儲(仮,介[w]);i+=1;}万}#[derive(Default)]struct
佩{且:C,両:C,下:C,亳:C,丳:C,伢:C,丱:C,仜:C,}#[derive(Clone,Copy)]struct 亻{且:C,両:C,下:C,丳:C,亳:C,伢:C,丱:C,仜:C,九:C,佯:M,乃:了,}#[derive(Clone,Copy,PartialEq)]enum 了{侬,侣(佡),佢{亮:C},仍(仍),侠,}fn
償(j:&I,一:F)->[J;O]{let 丬=乤(j,G::q(T[一]));let 丨=乤(j,G::q(T[1-一]));let mut 亘=G::Q;let mut 买=G::Q;for c in j.map().丕.iter(){if 丬[c]==J::MAX||丨[c]==J::MAX{continue;}if
丬[c]==丨[c]{亘.並(c);}if 丬[c]<=丨[c]{买.並(c);}}let d=乤(j,亘);let mut 万=[J::MAX;O];for c in 买.iter(){万[c]=d[c];}万}fn 傝(j:&I,一:F,亘:&[J;O])->C{let d=乤(j,j.丂(一));(0..O).filter(|&c|亘[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亘[c]){侞=>2,侜=>1,依=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仍{偰,}impl 仍{fn 仼(self,a:C,b:C,d:C)->C{let 仗=(a-b).abs()/2;match self{仍::偰=>a.min(d/2),}}}fn
僂(j:&I,一:F,佺:仍)->[C;O]{let 丬=乤(j,G::q(T[一]));let 丨=乤(j,G::q(T[1-一]));let d=C::from(丬[T[1-一]]);let mut 万=[0;O];for c in 0..O{if 丬[c]!=J::MAX&&丨[c]!=J::MAX{万[c]=佺.仼(C::from(丬[c]),C::from(丨[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
佡{傆(C),}impl 佡{fn 仼(self,仗:C)->C{match self{佡::傆(亠)=>(亠-仗).max(0).pow(2),}}}type 伬=[C;4];fn 儅(j:&I,一:F)->[C;O]{struct 侦{丂:G,伍:[伦;O],仃:[伦;O],伝:[C;O],丳:[C;O],余:伦,}fn
佛(d:&mut 侦,v:F){d.余+=1;d.伍[v]=d.余;d.仃[v]=d.余;d.伝[v]=1;for w in(G::q(v).专()&d.丂).iter(){if d.伍[w]==0{佛(d,w);d.伝[v]+=d.伝[w];d.仃[v]=d.仃[v].min(d.仃[w]);if
d.仃[w]>=d.伍[v]{d.丳[v]+=d.伝[w];}}else{d.仃[v]=d.仃[v].min(d.伍[w]);}}}let mut d=侦{丂:j.丂(一),伍:[0;O],仃:[0;O],伝:[0;O],丳:[0;O],余:0,};let 争=T[一];if d.丂.丌(争){佛(&mut
d,争);}d.丳[争]=0;d.丳}fn 儇(j:&I,一:F)->佩{let 丂=j.丂(一);let 丳=儅(j,一);let 任=乤(j,G::q(T[1-一]));let mut 万=佩{且:C::from(丂.count()),両:j.両(一),下:j.下(一),丱:C::MAX,仜:儭(j,一)/2,..佩::default()};for
q in 丂.iter(){if 丳[q]>0{万.亳+=1;万.丳=万.丳.max(丳[q]);}if q!=T[一]&&(G::q(q).专()&丂).count()<=1{万.伢+=1;}万.丱=万.丱.min(C::from(任[q]));}万}fn 儬(j:&I,一:F,丸:&亻,伓:G)->C{let
働=C::from((j.丘(一)&伓).count());let s=儇(j,一);let o=丸;o.且*s.且+o.両*s.両+o.下*s.下-o.丳*s.丳-o.亳*s.亳-o.伢*s.伢-o.丱*s.丱.min(30)+o.仜*s.仜+o.九*働}fn 佇(j:&I)->G{伆::众(j).佇()}fn
僝(j:&I)->G{let 丬=乤(j,G::q(T[0]));let 丨=乤(j,G::q(T[1]));let mut 乵=G::Q;for c in j.map().丕.iter(){if 丬[c]!=J::MAX&&丨[c]!=J::MAX&&丬[c].abs_diff(丨[c])<=2{乵.並(c);}}乵}fn
付(j:&I)->[C;O]{let a=乤(j,G::q(T[0]));let b=乤(j,G::q(T[1]));let mut 万=[C::MAX;O];for c in 0..O{if a[c]!=J::MAX&&b[c]!=J::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
令{九:G,乵:G,二:[C;O],付:[C;O],乘:G,亘:[J;O],}impl 令{fn 众(j:&I,丸:&亻)->令{let 修=matches!(丸.乃,了::侬);let mut 二=[0;O];if let 了::侣(傯)=丸.乃{for(w,仗)in 二.iter_mut().zip(付(j)){*w=if
仗==C::MAX{0}else{傯.仼(仗)};}}if let 了::仍(佺)=丸.乃{二=僂(j,j.丢(),佺);}let(僼,乘)=match 丸.乃{了::佢{..}=>{let r=付(j);let mut f=G::Q;for(c,&仗)in r.iter().enumerate(){if
仗==0{f.並(c);}}(r,f)}_=>([C::MAX;O],G::Q),};令{二,付:僼,乘,亘:if 丸.乃==了::侠{償(j,j.丢())}else{[J::MAX;O]},九:if 丸.九!=0||修{伆::众(j).佇()}else{G::Q},乵:if 修{僝(j)}else{G::Q},}}}fn
仯(j:&I,一:F,丸:&亻,乛:令)->伬{let 何=儬(j,一,丸,乛.九);match 丸.乃{了::侣(_)|了::仍(_)=>{let 丂=j.丂(一);let 儯:C=丂.iter().map(|c|乛.二[c]).sum();[C::from(丂.count()),儯,何,0]}了::佢{亮}=>{let
丂=j.丂(一);let d=乤(j,丂);let 僁:C=乛.乘.iter().map(|c|C::from(d[c]).min(亮)).sum();[C::from(丂.count()),-僁,何,0]}了::侠=>[C::from(j.丂(一).count()),傝(j,一,&乛.亘),何,0,],了::侬=>{let
丘=j.丘(一);let 九=C::from((丘&乛.九).count());let 乵=C::from((丘&乛.乵).count());match 丸.乃{_=>[C::from(j.丂(一).count()),九,乵,何],}}}}fn 佫(j:&I,丆:&[L])->I{let mut 丅=j.clone();丅.侊(丆);if
丅.丞().is_none(){丅.侊(&[]);}丅}fn 丆(j:&I,丮:&[丫],业:丿)->K<L>{侘(j,&丮[F::from(业.二)%丮.len()],业.亾,)}fn 俿(j:&I,丮:&[丫],与:&[丿],乮:丿,习:F,)->I{let mut 亟=j.clone();for
丏 in 0..习{if 亟.丞().is_some(){break;}let 业=与.get(丏).copied().unwrap_or(乮);亟=佫(&亟,&丆(&亟,丮,业));}亟}fn 儒(j:&I,丮:&[丫],佯:M)->K<(丿,K<L>)>{let mut 万:K<(丿,K<L>)>
=K::new();for 二 in 0..丮.len().min(F::from(J::MAX)){for&亾 in&倮{let 业=丿{二:二 as J,亾,};let c=丆(j,丮,业);if!万.iter().any(|(_,丝)|*丝==c){万.push((业,c));}}}万}fn 傜(j:&I,丮:&[丫],乮:丿,习:F,乿:F,亱:P<乖>,丸:&亻,)->K<丿>{let
丁=j.丢();let 伙=||亱.is_some_and(|t|乖::now()>=t);let 乛=令::众(j,丸);let 享=|与:&[丿]|仯(&俿(j,丮,与,乮,习),丁,丸,乛);let mut 上:(伬,K<丿>)=(享(&[]),K::new());let mut 乘:K<(I,K<丿>)>
=vec![(j.clone(),K::new())];for 傲 in 0..习{let mut 亯:K<(伬,I,K<丿>)> =K::new();let mut 乏:HashMap<Z,F> =HashMap::new();for(俵,与)in&乘{if 伙(){break;}for(业,c)in
儒(俵,丮,丸.佯){let 丅=佫(俵,&c);let mut 併=与.clone();併.push(业);let v=仯(&丅,丁,丸,乛);let 仯=侏(&丅,丁);match 乏.get(&仯){Some(&丵)if 亯[丵].0>=v=>{}Some(&丵)=>亯[丵]=(v,丅,併),None=>{乏.insert(仯,亯.len());亯.push((v,丅,併));}}}}if
亯.is_empty(){break;}亯.sort_by(|a,b|b.0 .cmp(&a.0));亯.truncate(乿);let 亴=傲+1==习||伙();for(i,(_,_,与))in 亯.iter().take(if 亴{乿}else{1}).enumerate(){if i>0&&伙(){break;}let
v=享(与);if v>上.0{上=(v,与.clone());}}if 亴{break;}乘=亯.into_iter().map(|(_,s,p)|(s,p)).collect();}上.1}fn 与(j:&I,丮:&[丫],乮:丿,习:F,僜:F,亱:P<乖>,丸:&亻,)->K<丿>{let 丁=j.丢();let
乛=令::众(j,丸);let 享=|与:&[丿]|仯(&俿(j,丮,与,乮,习),丁,丸,乛);let mut 上:(伬,K<丿>)=(享(&[]),K::new());let mut 乿=2;loop{let 乌=傜(j,丮,乮,习,乿,亱,丸);let v=享(&乌);if v>上.0{上=(v,乌);}let
伙=亱.is_some_and(|t|乖::now()>=t);if 伙||(亱.is_none()&&乿>=僜){break;}乿*=2;}上.1}const 偾:Y=7;fn 俺(一:F,乶:M)->丫{丫{住:J::MAX,亰:2,佂:18,伲:0,佖:乶&&一==1,佈:乶&&一==0,..丫::伱}}fn
倇(j:&I,丁:F,乶:M)->C{let mut j=j.clone();let 丷=俺(丁,乶);let 丨=俺(1-丁,false);loop{if j.丞().is_some()||j.乁()>=偾||互(&j){break;}let 乙=if j.丢()==丁{&丷}else{&丨};let
丆=侘(&j,乙,乴::伄);j.侊(&丆);}let 丬=乤(&j,j.丂(丁));let 丝=乤(&j,j.丂(1-丁));let mut 侈=0;for c in j.map().丕.iter(){match 丬[c].cmp(&丝[c]){侞=>侈+=1,依=>侈-=1,侜=>{}}}侈}fn
僠(j:&I,丁:F)->M{倇(j,丁,true)>=倇(j,丁,false)}const 假:F=4+12;fn 习(侁:impl BufRead,mut 佊:impl Write,mut 佭:impl FnMut(&str,&str,Y,乖)->乜,)->Result<(),乜>{let mut
乂=侭{倃:侁};let Some(first)=乂.为()?else{return Ok(());};let mut 仭=format!("{first}\n");乂.take(东(&first,"mine spot count")?,&mut 仭)?;let mut 丏=0;loop{let Some(first)=乂.为()?else{return
Ok(());};let 乔=乖::now();丏+=1;let mut 亓=format!("{first}\n");乂.take(假-1,&mut 亓)?;for 乡 in["building count","unit count"]{let 为=乂.倅()?;let n=东(&为,乡)?;亓.push_str(&为);亓.push('\n');乂.take(n,&mut
亓)?;}let 佭=佭(&仭,&亓,丏,乔);writeln!(佊,"{}",佭).and_then(|()|佊.flush()).map_err(|仒|format!("turn {}: cannot write the answer: {}",丏,仒))?;}}struct 侭<R>{倃:R,}impl<R:BufRead>侭<R>{fn
为(&mut self)->Result<P<乜>,乜>{let mut 为=乜::new();match self.倃.read_line(&mut 为){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(为.trim_end_matches(['\r','\n']).to_string())),Err(仒)=>Err(format!("cannot read input: {}",仒)),}}fn
倅(&mut self)->Result<乜,乜>{self.为()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亓:&mut String)->Result<(),乜>{for
_ in 0..n{亓.push_str(&self.倅()?);亓.push('\n');}Ok(())}}fn 东(为:&str,乡:&str)->Result<F,乜>{match 为.trim().parse::<F>(){Ok(n)if n<=偛=>Ok(n),_=>Err(format!("bad {} {:?}",乡,为)),}}const
偛:F=144;const 傈:C=3;const 偐:C=2;const 偟:F=16;fn 僱(j:&I,万:&mut Vec<L>){let 一=j.丢();let mut 亞=侲{s:j.clone(),一,乄:1-一,世:T[1-一],佁:T[一],丏:j.乁(),万,};亞.伜();}struct
侲<'a>{s:I,一:F,乄:F,世:F,佁:F,丏:Y,万:&'a mut Vec<L>,}fn 佝(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 來(丟:Y,q:F)->L{let(x,y)=佝(q);L::五{丟,x,y}}fn 倞(七:J,q:F)->L{let(x,y)=佝(q);L::亇{七,x,y}}impl
侲<'_>{fn 伜(&mut self){let l=self;if l.仂(){return;}l.亜();if l.仂(){return;}l.予();l.儥();}fn 乑(&self,不:F,乕:F)->C{C::from(self.s.map().之(不,乕))}fn 乆(&mut self,丒:L)->M{let
乪=self.s.乆(丒);if 乪{self.万.push(丒);}乪}fn 份(&self,串:&I)->M{串.丞()==Some(乸::亖(self.一))}fn 仂(&mut self)->M{let l=self;if l.s.丞().is_some(){return false;}for
q in l.s.些().iter(){if l.乑(q,l.世)!=1{continue;}let Some((丟,_))=l.s.仚(q)else{continue;};let 丒=來(丟,l.世);let mut 串=l.s.clone();if 串.乆(丒)&&l.份(&串){return l.乆(丒);}}let
Some(义)=l.傦()else{return false;};let mut 串=l.s.clone();if!义.iter().all(|&丒|串.乆(丒))||!l.份(&串){return false;}for 丒 in 义{l.乆(丒);}true}fn 傦(&self)->P<K<L>>{let
l=self;const 侨:C=C::MAX;let 云=l.s.丶().亚();let 丰:K<G> =(1..=云).map(|七|l.s.乗(l.一,七)).collect();let 伐=|q:F|{丰.iter().position(|么|么.丌(q)).map(|丈|(丈 as J+1,10*(丈
as C+1)))};let 丂=l.s.丂(l.一);let mut 三=[侨;O];let mut 乇=[F::MAX;O];let mut 乪=[false;O];for q in 丂.iter(){三[q]=0;}loop{let mut 丅:P<F> =None;for q in 0..O{if!乪[q]&&三[q]<侨&&丅.is_none_or(|n|三[q]<三[n]){丅=Some(q);}}let
Some(q)=丅 else{break;};if 三[q]>l.s.下(l.一){break;}乪[q]=true;if q==l.世{break;}for&乣 in&l.s.map().专[0][q]{if 乣==井{break;}let 乣=F::from(乣);if 乪[乣]||丂.丌(乣){continue;}let
Some((_,仆))=伐(乣)else{continue;};if 三[q]+仆<三[乣]{三[乣]=三[q]+仆;乇[乣]=q;}}}if 三[l.世]>l.s.下(l.一){return None;}let mut 义=K::new();let mut q=l.世;while!丂.丌(q){let(七,_)=伐(q)?;义.push(倞(七,q));q=乇[q];}义.reverse();Some(义)}fn
亨(&self,个:&I)->C{let(丁,今)=(self.一,self.乄);let 乇=&self.s;let 东=|么:G|C::from(么.count());let 丐=东(个.丘(丁))-东(乇.丘(丁));let 佗=东(乇.丘(今))-东(个.丘(今));let 僙=东(乇.丂(今))-东(个.丂(今));let
佄=乇.仵(今)-个.仵(今);let 严=东(乇.严()&乇.丘(今))-东(个.严()&个.丘(今));12*丐+20*佗+8*(僙-佗).max(0)+5*佄+25*严}fn 倐(&self,q:F)->C{let l=self;let 久=l.s.map().丧.丌(q);if 久&&l.s.丶().伴()&&!l.s.丘(l.一).丌(q){20}else{0}}fn
俛(&self,丑:C)->M{let l=self;l.s.丄(l.乄).iter().any(|q|l.乑(q,l.佁)<=丑)}fn 亜(&mut self){let l=self;let mut 丄:K<(C,F)> =l.s.些().iter().map(|q|(l.乑(q,l.世),q)).collect();丄.sort_unstable();for(仁,q)in
丄{if l.s.丞().is_some(){return;}let Some((丟,七))=l.s.仚(q)else{continue;};let 丰=l.s.乗(l.一,七);let 乣=l.s.map().专[l.一][q];let mut 上:P<(C,F)> =None;for&丅 in 乣.iter().take_while(|&&丅|丅!=井){let
丅=F::from(丅);if!丰.丌(丅){continue;}let mut 串=l.s.clone();if!串.乆(來(丟,丅)){continue;}let 丛=if l.份(&串){100000}else{l.亨(&串)+10*(仁-l.乑(丅,l.世))+l.倐(丅)};if 上.is_none_or(|(亠,_)|丛>亠){上=Some((丛,丅));}}if
let Some((丛,丅))=上{if 丛>0{l.乆(來(丟,丅));}}}}fn 予(&mut self){let l=self;if l.s.丞().is_some(){return;}if l.俛(傈){l.儡();}else{l.严();}}fn 儡(&mut self){let l=self;if!l.s.丶().伇()||l.s.下(l.一)<亡{return;}let
乣=l.s.map().专[l.一][l.佁];let 且:K<F> =乣.iter().take_while(|&&q|q!=井).map(|&q|F::from(q)).collect();let 丷=l.s.丘(l.一);if 且.iter().any(|&q|丷.丌(q)&&l.s.乳().丌(q)){return;}for
q in 且{let(x,y)=佝(q);if l.乆(L::于{x,y}){return;}}}fn 严(&mut self){let l=self;if!l.s.丶().伴(){return;}while l.s.下(l.一)>=亡{let 丼=l.s.map().丧&l.s.丘(l.一)&l.s.丂(l.一)&l.s.仑();let
Some(q)=丼.iter().min_by_key(|&q|(l.乑(q,l.佁),q))else{return;};let(x,y)=佝(q);if!l.乆(L::亢{x,y}){return;}}}fn 儥(&mut self){let l=self;let 倆=if l.丏<=3{0}else{5};for
_ in 0..偟{if l.s.丞().is_some(){return;}let 下=l.s.下(l.一);if 下<10{return;}let 像=l.俛(偐);let 乥=l.s.仕(l.一);let mut 上:P<(C,L)> =None;let mut 侑:P<(C,L)> =None;let
mut 俁=G::Q;for 七 in 1..=l.s.丶().亚(){let 丰=l.s.乗(l.一,七);let 亶=(乥&丰).丗(俁);俁=丰;let 仆=10*C::from(七);if 仆>下{continue;}for q in 亶.iter(){let 丒=倞(七,q);let mut
串=l.s.clone();if!串.乆(丒){continue;}let 乫=串.下(l.一);let 両=串.両(l.一);let 佄=l.s.仵(l.乄)-串.仵(l.乄);let 傖=if 佄>0&&像{乫+両>=0}else{両>=0&&(乫>=倆||佄>0)};if!傖{continue;}let
亨=l.亨(&串);let 丛=亨+l.倐(q)-6*l.乑(q,l.世)-10*(C::from(七)-1);if 亨>0{if 上.is_none_or(|(亠,_)|丛>亠){上=Some((丛,丒));}}else if 両>=3&&乫>=倆+10&&七==1{if 侑.is_none_or(|(亠,_)|丛>亠){侑=Some((丛,丒));}}}}let
Some((_,丒))=上.or(侑)else{return;};if!l.乆(丒){return;}}}}fn 僈(j:&I,万:&mut Vec<L>){万.clear();僱(j,万);}const 乩:C=C::MAX;const 偞:F=8;struct 仟{三:[C;O],乇:[J;O],}fn
似(j:&I,一:F,亜:M,世:F)->C{俑(j,一,亅(j,一,亜),世)}fn 俑(j:&I,一:F,亅:G,世:F)->C{let mut 三=乩;伒(j,一,亅,|业,丽|{if 丽.丌(世){三=10*业 as C;}三!=乩});三}fn 俒(j:&I,一:F,亅:G,世:F,丑:C,)->C{let
mut 三=乩;伒(j,一,亅,|业,丽|{if 10*业 as C>丑{return true;}if 丽.丌(世){三=10*业 as C;}三!=乩});三}fn 僷(j:&I,一:F,亅:G,丯:C,世:F,丑:C,)->(G,C){let mut 互=G::Q;let mut 三=乩;伒(j,一,亅,|业,丽|{let
丵=10*业 as C;if 丵>丯&&(丵>丑||三!=乩){return true;}if 丵<=丯{互|=丽;}if 丵<=丑&&三==乩&&丽.丌(世){三=丵;}三!=乩&&丵+10>丯});(互.丗(j.丂(一)),三)}fn 储(j:&I,一:F,亜:M,世:F,丑:C,)->C{俒(j,一,亅(j,一,亜),世,丑)}fn
僸(j:&I,一:F,亅:G,丯:C)->G{let mut 互=G::Q;伒(j,一,亅,|业,丽|{if 10*业 as C>丯{return true;}互|=丽;false});互.丗(j.丂(一))}fn 傪(j:&I,一:F,亅:G)->[C;O]{let mut 仏=[乩;O];伒(j,一,亅,|业,丽|{for
q in 丽.iter(){仏[q]=10*业 as C;}false});仏}fn 亅(j:&I,一:F,亜:M)->G{if 亜&&一==j.丢(){j.些()}else{G::Q}}fn 伒(j:&I,一:F,亅:G,mut 佛:impl FnMut(F,G)->M,){let 云=j.丶().亚();let
mut 伐=[G::Q;3];let mut 乗=[G::Q;3];let mut 乏=G::Q;for 七 in 1..=云{let 么=j.乗(一,七);乗[F::from(七)-1]=么;伐[F::from(七)-1]=么.丗(乏);乏|=么;}let mut 乎=[j.丂(一),G::Q,G::Q,G::Q];let
僢=亅&j.丄(一);for 七 in 1..=云{let 儛=僢&j.仛(七);乎[0]|=儛.专()&乗[F::from(七)-1];}let mut 乪=G::Q;for 业 in 0..{let 丽=乎[业%4].丗(乪);乎[业%4]=G::Q;if 佛(业,丽){return;}乪|=丽;let
丅=丽.专().丗(乪);for(傗,且)in 伐.iter().enumerate(){乎[(业+傗+1)%4]|=丅&*且;}if 乎.iter().all(|么|么.丗(乪).is_empty()){break;}}}impl 仟{fn 丽(j:&I,一:F,亜:M)->仟{let 云=F::from(j.丶().亚());let
mut 丰=[G::Q;3];for(丈,么)in 丰.iter_mut().enumerate().take(云){*么=j.乗(一,丈 as J+1);}let 丂=j.丂(一);let 专=&j.map().专[0];let mut 三=[乩;O];let mut 乇=[井;O];let mut
乎=[0u8;O];let mut 东=0;let mut 倌=G::Q;for q in 丂.iter(){三[q]=0;乎[东]=q as J;东+=1;}if 亜&&一==j.丢(){for 不 in j.些().iter(){let Some(七)=j.儩(不)else{continue;};let
主=G::q(不).专()&丰[F::from(七)-1];for q in 主.iter(){if 三[q]!=0{三[q]=0;乎[东]=q as J;东+=1;}}}}while 东>0{let mut 上=0;for 丈 in 1..东{let(a,b)=(F::from(乎[丈]),F::from(乎[上]));if(三[a],a)<(三[b],b){上=丈;}}let
q=F::from(乎[上]);东-=1;乎[上]=乎[东];倌.並(q);for&丅 in&专[q]{if 丅==井{break;}let 丅=F::from(丅);if 倌.丌(丅)||丂.丌(丅){continue;}let Some(七)=丰[..云].iter().position(|么|么.丌(丅))else{continue;};let
倝=三[q]+10*(七 as C+1);if 倝<三[丅]{if 三[丅]==乩{乎[东]=丅 as J;东+=1;}三[丅]=倝;乇[丅]=q as J;}}}仟{三,乇}}fn path(&self,世:F)->K<F>{let mut path=K::new();if 世>=O||self.三[世]==乩{return
path;}let mut q=世;while self.乇[q]!=井{path.push(q);q=F::from(self.乇[q]);}path.reverse();path}}struct 伩{丆:K<L>,三:C,}fn 僛(j:&I,一:F,q:F)->P<J>{(1..=j.丶().亚()).find(|&七|j.乗(一,七).丌(q))}fn
僻(乒:&mut I,丁:F,什:F,丯:C,丆:&mut Vec<L>,乾:&mut i64,)->M{loop{if 乒.丞()==Some(乸::亖(丁)){return true;}if 乒.丘(丁).丌(什)&&乒.丂(丁).丌(什){return true;}let 丱=仟::丽(乒,丁,false);let
三=丱.三[什];if 三==乩||*乾+三>丯{return false;}let Some(&q)=丱.path(什).first()else{return false;};let Some(七)=僛(乒,丁,q)else{return false;};let 丒=L::亇{七,x:(q%U)as
J,y:(q/U)as J,};if!乒.乆(丒){return false;}*乾+=10*C::from(七);丆.push(丒);}}fn 侾(j:&I,丁:F,僇:&[F],丯:C)->P<伩>{let mut 乒=j.clone();let mut 丆=K::new();let mut 乾=0;for&什
in 僇{if!僻(&mut 乒,丁,什,丯,&mut 丆,&mut 乾){return None;}}(乾<=丯).then_some(伩{丆,三:乾,})}fn 儦(j:&I,丁:F,世:F)->C{let 丕=j.map().丕;let 丘=j.丘(丁)&丕;let 俊=|mut 乀:G|loop{let
丅=乀|(乀.专()&丘);if 丅==乀{return 乀;}乀=丅;};let mut 乀=俊(j.丂(丁));let mut 主=0;while!乀.丌(世){let 丽=乀.专().丗(乀)&丕;if 丽.is_empty(){return C::MAX/20;}乀=俊(乀|丽);主+=1;}主}fn
佴(j:&I,世:F,丯:C)->P<伩>{if 丯<0||j.丞().is_some()||世>=O||j.map().乧.丌(世){return None;}let 丁=j.丢();if j.丘(丁).丌(世)&&j.丂(丁).丌(世){return Some(伩{丆:K::new(),三:0,});}if
10*儦(j,丁,世)>丯{return None;}let mut 上=侾(j,丁,&[世],丯);let first=仟::丽(j,丁,false);let mut 乳:K<F> =(j.乳()&j.丘(1-丁)).iter().filter(|&乲|乲!=世&&first.三[乲]!=乩).collect();乳.sort_by_key(|&乲|(j.map().之(乲,世),乲));乳.truncate(偞);for
乲 in 乳{if let Some(义)=侾(j,丁,&[乲,世],丯){if 上.as_ref().is_none_or(|亠|义.三<亠.三){上=Some(义);}}}上}const 偝:F=20000;struct 伫{丆:K<L>,三:C,且:C,丄:C,予:C,両:C,丠:C,}struct
佤{且:C,丄:C,予:C,}fn 俧(j:&I,一:F)->佤{let 丂=j.丂(一);let 丄=j.丄(一)&丂;let 丛=侙(j,丄);佤{且:C::from(丂.count()),丄:丛,予:C::from(((j.严()|j.乳())&丂).count()),}}struct 侴{丁:F,仿:G,乇:佤,両:C,仴:F,丯:C,价:F,path:K<L>,乌:K<伫>,index:HashMap<伃,F,BuildHasherDefault<DefaultHasher>>,}type
伃=[Z;3];fn 儱(mut 乻:伃,q:F)->伃{乻[q/64]|=1<<(q%64);乻}impl 侴{fn 俘(&mut self,乒:&I,亴:P<F>,佗:伃,三:C,)->M{let l=self;let 丁=l.丁;let 亶=match 亴{None=>乒.仕(丁),Some(q)=>G::q(q).专(),}&l.仿;let
亶=亶.丗(乒.丘(丁));let mut 丰=[G::Q;3];for 七 in 1..=乒.丶().亚(){丰[F::from(七)-1]=乒.乗(丁,七);}for q in 亶.iter(){let 云=F::from(乒.丶().亚());let Some(丈)=丰[..云].iter().position(|么|么.丌(q))else{continue;};let
七=丈 as J+1;let 仆=10*C::from(七);if 三+仆>l.丯{continue;}if l.价>=偝{return false;}l.价+=1;let mut 丅=乒.clone();let 丒=L::亇{七,x:(q%U)as J,y:(q/U)as J,};if!丅.乆(丒){continue;}l.path.push(丒);let
並=儱(佗,q);l.價(&丅,並,三+仆);let 傱=l.path.len()<l.仴&&丅.丞().is_none();let 僅=!傱||l.俘(&丅,Some(q),並,三+仆);l.path.pop();if!僅{return false;}}true}fn 價(&mut self,个:&I,並:伃,三:C){let
l=self;let 优=1-l.丁;let 乼=俧(个,优);let 且=l.乇.且-乼.且;let 丄=l.乇.丄-乼.丄;if 且<=0&&丄<=0{return;}let 予=l.乇.予-乼.予;let 両=个.両(l.丁)-l.両;let 儵=个.丞()==Some(乸::亖(l.丁));let
丠=if 儵{C::MAX/2}else{3*且+丄+10*予+2*両-三};if let Some(&丵)=l.index.get(&並){if 三>=l.乌[丵].三{return;}}let 丳=伫{丆:l.path.clone(),三,且,丄,予,両,丠,};match l.index.get(&並){Some(&丵)=>l.乌[丵]=丳,None=>{l.index.insert(並,l.乌.len());l.乌.push(丳);}}}}fn
俖(j:&I,仴:F,丯:C,丑:F)->K<伫>{临(j,仴,丯,丑).0}fn 临(j:&I,仴:F,丯:C,丑:F)->(K<伫>,F){if j.丞().is_some()||仴==0||丑==0{return(K::new(),0);}let 丁=j.丢();let 优=1-丁;let mut
伜=侴{丁,仿:j.丘(优)|j.丘(优).专(),乇:俧(j,优),両:j.両(丁),仴,丯,价:0,path:K::new(),乌:K::new(),index:HashMap::default(),};伜.俘(j,None,[0;3],0);let 价=伜.价;let mut 乌=伜.乌;乌.sort_by(|a,b|b.丠.cmp(&a.丠).then(a.三.cmp(&b.三)));乌.truncate(丑);(乌,价)}const
代:C=1000000;const 佦:C=200;fn 侐(j:&I,一:F)->[C;5]{let 丂=j.丂(一);let 丄=侙(j,j.丄(一)&丂);[j.下(一),3*j.両(一),4*C::from(丂.count()),丄,10*C::from((j.乳()&丂).count()),]}fn
侙(j:&I,且:G)->C{(1..=3u8).map(|七|{10*C::from(七)*C::from((且&j.仛(七)).count())}).sum()}fn 买(j:&I,一:F)->C{侐(j,一).iter().sum()}fn 俰(j:&I,一:F,乬:G)->C{let 丑=j.下(一)+j.両(一)+佦;俠(j,一,俒(j,一,乬,T[1-一],丑),)}fn
俯(j:&I,一:F,乬:G)->(C,G){let 丯=j.下(一)+j.両(一);let(丱,三)=僷(j,一,乬,丯,T[1-一],丯+佦,);(俠(j,一,三),丱)}fn 俠(j:&I,一:F,三:C)->C{if 三==乩{return C::MIN;}j.下(一)+j.両(一)-三}fn
佌(仳:C)->C{仳.clamp(-佦,0)}fn 傽(j:&I,一:F,乬:[G;2],)->(C,[C;2]){let 丝=1-一;俜(j,一,||{[俰(j,一,乬[0]),俰(j,丝,乬[1]),]})}fn 俜(j:&I,一:F,亩:impl FnOnce()->[C;2],)->(C,[C;2]){let
丝=1-一;match j.丞(){Some(乸::亖(儰))=>{return(if 儰==一{代}else{-代},[0,0])}Some(乸::侧)=>return(0,[0,0]),None=>{}}let mut 丠=买(j,一)-买(j,丝);if 一==j.丢(){let mut 丅=j.clone();丅.伎();if
丅.丞().is_none()&&储(&丅,丝,true,T[一],丅.下(丝))!=乩{丠-=代/2;}}let 亩=亩();(丠+佌(亩[0])-佌(亩[1]),亩)}
