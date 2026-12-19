// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type C=usize;type I=u8;type 併=u16;type O=u32;type 丩=u64;type 佁=u128;type 佴=i32;type F=i64;type 亀=f64;type M=bool;type 九=String;type 乯=Instant;type K<T>=Vec<T>;type
P<T>=Option<T>;use std::cell::RefCell;use std::collections::{BTreeMap,BTreeSet,HashMap};use std::collections::hash_map::DefaultHasher;use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::{Arc,OnceLock};use std::time::{Duration,Instant};const
僶:M=true;fn 冎(l:&J,丁:C,佬:F,串:G,並:F)->M{let 七=l.両();let 丱=1-七;let 偾=僶&&並<=l.下(丱)+2*l.丢(丱).max(0);let 佀=G::丁(丁)|G::丁(丁).丏();if!偾&&(佀&串).is_empty(){return
false;}let(x,y)=乮(丁);let mut 乛=l.clone();if!乛.乖(L::亢{x,y}){return false;}if 佫(&乛,七)<佬{return true;}偾&&佒(&乛,丱,false,U[七])>並}const 免:M=false;const 儖:I=2;const
倹:I=1;const 借:I=2;const 侁:C=0;const 係:C=2;const 償:M=false;const 儡:M=false;const 儠:M=false;const 儞:M=false;const 儂:C=4;const 倛:C=5;#[derive(Clone)]enum
丰{仨(L),亻(K<L>),}impl 丰{fn 三(&self)->&[L]{match self{丰::仨(丗)=>std::slice::from_ref(丗),丰::亻(三)=>三,}}}fn 乮(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 偶(l:&J,万:&mut
Vec<丰>){万.clear();if l.丣().is_some(){return;}let 七=l.両();let 亵=l.久().什();let mut 丳=[G::T;4];for 丅 in 1..=亵{丳[C::from(丅)]=l.乊(七,丅);}for 上 in l.亍().iter(){let
Some((丌,丅))=l.仗(上)else{continue;};let 义=G::丁(上).丏()&丳[C::from(丅)];for 两 in 义.iter(){let(x,y)=乮(两);万.push(丰::仨(L::五{丌,x,y}));}}let 下=l.下(七);let 丄=l.丄(七);let
丼=l.仳(七);let 亓=match 儖{0=>丼,1=>{let 佐=l.map().valid.世(丄).丏()&丄;丼.世(丄)|佐}_=>丼.世(丄),};for 丅 in 1..=亵{let 不=10*F::from(丅);if 下<不{break;}let mut 且=亓&丳[C::from(丅)];for
冡 in 1..丅{且=且.世(丳[C::from(冡)]);}for 丁 in 且.iter(){let(x,y)=乮(丁);万.push(丰::仨(L::乏{丅,x,y}));}}if 下>=人{let 丮=l.丒(七)&丼&l.伆();if l.久().來(){for 丁 in(丮&l.map().么).iter(){let(x,y)=乮(丁);万.push(丰::仨(L::付{x,y}));}}if
l.久().伣(){let 佐=l.map().valid.世(l.丒(七)).丏();let 且=(丮&佐).世(l.map().么);let 串=串(l,1-七);let 佬=F::from((串&l.丄(七)).count());let 並=佒(l,1-七,false,U[七]);let 丫=if
免{let(从,侕)=乘(l,七);从.世(侕)}else{G::T};for 丁 in 且.iter().filter(|&丁|{let 佀=G::丁(丁)|G::丁(丁).丏();!(佀&丫).is_empty()||冎(l,丁,佬,串,並)}){let(x,y)=乮(丁);万.push(丰::仨(L::亢{x,y}));}}}let
再=match 倹{1=>人,2=>10,_=>F::MAX,};if 下>=再{let 串=串(l,1-七);let 仃=l.map().valid.世(l.丒(七)|l.丒(1-七));for 上 in(l.亍()&串).iter(){let Some((丌,丅))=l.仗(上)else{continue;};let
义=G::丁(上).丏()&丳[C::from(丅)]&仃;let(伊,伋)=乮(上);let 仐=if 倹==1{if l.map().么.test(上){continue;}L::亢{x:伊,y:伋}}else{L::乏{丅:1,x:伊,y:伋,}};for 两 in 义.iter(){let(x,y)=乮(两);万.push(丰::亻(vec![L::五{丌,x,y},仐]));}}}if
借!=0&&下>=人&&l.久().伣(){冂(l,&丳,万);}if 侁!=0&&下>=20{凊(l,丳[1],下,万);}if 儞{兲(l,丳[1],下,万);}for 丷 in 偦(l,倛,下,儂){if 丷.三.len()>1{万.push(丰::亻(丷.三));}}if let Some(並)=俗(l,U[1-七],下){if
並.三.len()>1{万.push(丰::亻(並.三));}}}fn 冂(l:&J,丳:&[G;4],万:&mut Vec<丰>){let 七=l.両();let 丱=1-七;let 串=串(l,丱);let 严=l.丒(七);let 业=l.丒(丱);let 佐=业.丏();let 么=l.map().么;for
上 in(l.亍()&串&l.丄(七)).iter(){if 么.test(上){continue;}let Some((丌,丅))=l.仗(上)else{continue;};let 兘=l.map().丛(上,U[丱]);let 义=G::丁(上).丏()&丳[C::from(丅)];let(伊,伋)=乮(上);for
两 in 义.iter(){let 俍=match 借{1=>严.test(两)&&l.map().丛(两,U[丱])>兘,2=>严.test(两)&&佐.test(两),_=>严.test(两)||(业.test(两)&&两!=U[丱]),};if!俍{continue;}let(x,y)=乮(两);万.push(丰::亻(vec![L::五{丌,x,y},L::亢{x:伊,y:伋},]));}}}fn
凊(l:&J,修:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 仃=丯.valid.世(l.丒(七)|l.丒(1-七));let 丫=仃&修;let 亓:K<C> =(l.丄(七).丏()&丫).iter().collect();if 亓.is_empty(){return;}let
俵=|与:C|{亓.iter().copied().min_by_key(|&丁|(丯.丛(丁,与),丁))};let mut 俘:K<(C,C)> =K::new();if 償{for 丟 in 凋(l,&亓){if let Some(乍)=俵(丟){俘.push((乍,丟));}}}else{let
与=U[1-七];let mut 倄=亓.clone();倄.sort_by_key(|&丁|(丯.丛(丁,与),丁));倄.truncate(係);俘.extend(倄.into_iter().map(|乍|(乍,与)));}let 仒=C::try_from(下/10).unwrap_or(0).min(侁);for(乍,与)in
俘{let mut 並=vec![乍];let mut 他=G::丁(乍);while 並.len()<仒{let 二=並[並.len()-1];if 二==与{break;}let 丆=(G::丁(二).丏()&丫).世(他).iter().min_by_key(|&丁|(丯.丛(丁,与),丁));let
Some(丆)=丆 else{break;};並.push(丆);他.set(丆);let 三=並.iter().map(|&丁|{let(x,y)=乮(丁);L::乏{丅:1,x,y}}).collect();万.push(丰::亻(三));}if 儠{冝(l,&並,万);}}}fn 冝(l:&J,並:&[C],万:&mut
Vec<丰>){let 七=l.両();let 乍=並[0];let 乼=l.亍()&l.丈(七)&G::丁(乍).丏();for 上 in 乼.iter(){let Some((丌,丅))=l.仗(上)else{continue;};if!l.乊(七,丅).test(乍){continue;}let(x,y)=乮(乍);let
mut 三=vec![L::五{丌,x,y}];for&丁 in&並[1..]{let(x,y)=乮(丁);三.push(L::乏{丅:1,x,y});万.push(丰::亻(三.clone()));}}}fn 凋(l:&J,亓:&[C])->K<C>{let 七=l.両();let 丯=l.map();let(丿,丶)=侔(l);let
严:K<C> =l.丈(七).iter().collect();let 业:K<C> =l.丈(1-七).iter().collect();let 侓=|丟:C|{亓.iter().map(|&丁|丯.丛(丁,丟)).min().unwrap_or(I::MAX)};let 內=|丟:C|{let 串=侓(丟);严.iter().any(|&令|{let
d=丯.丛(令,丟);d<=串&&业.iter().all(|&丱|d<丯.丛(丱,丟))})};let 俰=|丟:C|{儡&&(l.丒(1-七).test(丟)||业.iter().any(|&丱|丯.丛(丱,丟)<侓(丟)))};let 丫=|且:G|->K<C>{let mut 亥:K<C> =且.世(l.丒(七)).iter().filter(|&丟|侓(丟)!=I::MAX&&!內(丟)&&!俰(丟)).collect();亥.sort_by_key(|&丟|(侓(丟),丟));亥};let
mut 亥=丫(丶);if 亥.is_empty(){亥=丫(丿);}亥.truncate(係);亥}fn 兪(l:&J)->K<C>{let 七=l.両();let 丯=l.map();let(丿,丶)=侔(l);let 丄=l.丄(七);let 严=l.丒(七);let 串=串(l,1-七);let
业:K<C> =l.丈(1-七).iter().collect();let 偳=|丁:C|{丄.iter().map(|a|丯.丛(a,丁)).min().unwrap_or(I::MAX)};let mut 且:K<C> =(丿|丶).iter().filter(|&丁|{if 严.test(丁){丄.test(丁)&&串.test(丁)}else{!l.丒(1-七).test(丁)&&业.iter().any(|&e|丯.丛(e,丁)<偳(丁))}}).collect();且.sort_by_key(|&丁|(I::from(!丶.test(丁)),偳(丁),丁));且.truncate(
2*係);且}fn 兲(l:&J,修:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 仃=丯.valid.世(l.丒(七)|l.丒(1-七));let 丫=仃&修;let 丄=l.丄(七);let 丮=丄&l.伆();let 冠=if 侁==0{3}else{侁};for
丁 in 兪(l){if!l.丒(七).test(丁){let 乍=(丄.丏()&丫).iter().min_by_key(|&c|(丯.丛(c,丁),c));if let Some(乍)=乍{let mut 並=vec![乍];let mut 他=G::丁(乍);while 並[並.len()-1]!=丁&&並.len()<冠{let
二=並[並.len()-1];let 丆=(G::丁(二).丏()&丫).世(他).iter().min_by_key(|&c|(丯.丛(c,丁),c));let Some(丆)=丆 else{break;};並.push(丆);他.set(丆);}let 不=10*F::try_from(並.len()).unwrap_or(F::MAX);if
並.len()>=2&&並[並.len()-1]==丁&&不<=下{let 三=並.iter().map(|&c|{let(x,y)=乮(c);L::乏{丅:1,x,y}}).collect();万.push(丰::亻(三));}}}if 下>=人&&l.久().伣(){let 么=(G::丁(丁)|G::丁(丁).丏())&丮;for
乷 in 么.世(丯.么).iter(){let(x,y)=乮(乷);万.push(丰::仨(L::亢{x,y}));}}}}const 倯:I=2;const 儽:F=5;fn 乼(l:&J,丂:C)->G{俴(l,丂,倯)}fn 俴(l:&J,丂:C,上:I)->G{let mut 乼=G::T;if
上>3{return 乼;}for 丅 in 上.max(1)..=3{乼|=l.似(丅);}乼&l.丈(丂)&l.丄(丂)}fn 串(l:&J,乇:C)->G{let 乂=l.下(乇)+l.丢(乇);凃(l,乇,乼(l,乇),乂)}fn 仍(l:&J,丂:C)->G{串(l,1-丂)&l.丄(丂)}fn
佫(l:&J,丂:C)->F{F::from(仍(l,丂).count())}const 倮:F=4;fn 冦(且:F)->F{且/倮}fn 之(l:&J,丂:C,仍:G)->F{let 丄=l.丄(丂);let 之=(l.之()&丄).世(仍);let 且=F::from(丄.count());let
俒=if l.乙()<=僢{且/僡+僠}else{冦(且)};俒*F::from(之.count())}const 僢:O=15;const 僠:F=6;const 僡:F=倮;const 儨:F=2;const 侂:I=1;const 倸:I=3;const 儩:I=6;fn 冗(仱:I,丼:I,伈:I,d:I)->I{match
仱{0=>4,1 if d<=丼=>4,1=>0,_ if d<=丼=>4,_ if d>=伈=>0,_=>(4*O::from(伈-d)/O::from(伈-丼))as I,}}fn 僐(l:&J,丂:C)->F{let 丄=l.丄(丂);let 丱=if 侂==0{G::T}else{l.丄(1-丂)};let[a,b,c]=丄.佲();let[e,f,g]=丱.佲();let
mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^丂 as 丩).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let
丐=(hash as C)&(假-1);兎.with(|俔|{let mut 俔=俔.borrow_mut();let 仹=&mut 俔[丐];if 仹.0==丄&&仹.1==丱&&仹.2==丂 as I+1{return 仹.3;}let 中=if 侂==0{凶(丄,U[丂])}else if 侂==1{let
丵=l.map().valid;let mut 丼=丱&丵;for _ in 0..倸{丼=(丼|丼.丏())&丵;}凵(丄,U[丂],丼)}else{let d=为(l,丱);let mut 乧=[0u8;Q];for(w,&义)in 乧.iter_mut().zip(d.iter()){*w=冗(侂,倸,儩,义);}僑(丄,U[丂],&乧)};*仹=(丄,丱,丂
as I+1,中);中})}const 假:C=1<<15;thread_local!{static 兎:std::cell::RefCell<K<(G,G,I,F)>> =std::cell::RefCell::new(vec![(G::T,G::T,0,0);假]);}fn 冽(丄:G)->G{let
n=丄.侥();let s=丄.侦();let e=丄.傮();let w=丄.傯();let 冫=e.侥();let 冬=w.侥();let 凎=e.侦();let 凞=w.侦();let 冖=[n&冫&e,e&凎&s,s&凞&w,w&冬&n];let 仦=|a:G,b:G|(a|b).世(a&b);let
偉=|[a,b,c,d]:[G;4]|{let(储,偖)=(仦(a,b),a&b);let(傩,偘)=(仦(c,d),c&d);let t=储&傩;let 偗=仦(偖,偘);(仦(储,傩),仦(偗,t),(偖&偘)|(t&偗))};let(冐,偺,冑)=偉([n,e,s,w]);let(具,偪,典)=偉(冖);let
偐=具.世(冐);let 僓=仦(偺,偪);let 公=仦(僓,偐);let 兙=偪.世(偺)|偐.世(僓);let 六=仦(仦(冑,典),兙);丄&(公|六)}fn 凵(丄:G,乵:C,丼:G)->F{if!丄.test(乵){return 0;}let 乶=丄.count();let mut 买=0i64;let
mut 仒=0i64;for v in(冽(丄)&丼).iter(){if v==乵{continue;}let 乲=丄.世(G::丁(v));let mut 予=G::丁(乵);loop{let 丆=(予|予.丏())&乲;if 丆==予{break;}予=丆;}let 丷=F::from(乶-1-予.count());if
丷>0{买+=4;仒=仒.max(4*丷);}}(买+仒)/4}fn 凶(丄:G,乵:C)->F{僑(丄,乵,&[4;Q])}fn 僑(丄:G,乵:C,乧:&[I;Q])->F{struct 佂<'a>{乧:&'a[I;Q],丄:G,亘:[I;Q],乴:[I;Q],size:[I;Q],任:I,买:F,仒:F,}fn
众(d:&mut 佂<'_>,v:C)->I{d.任+=1;let 亘=d.任;d.亘[v]=亘;let mut 乴=亘;let mut 俿=1u8;let mut 丷=0u8;for w in(G::丁(v).丏()&d.丄).iter(){if d.亘[w]==0{let 傽=众(d,w);俿+=傽;乴=乴.min(d.乴[w]);if
d.乴[w]>=亘{丷+=傽;}}else{乴=乴.min(d.亘[w]);}}d.乴[v]=乴;d.size[v]=俿;if 丷>0&&d.亘[v]>1{let w=F::from(d.乧[v]);d.买+=w;d.仒=d.仒.max(w*F::from(丷));}俿}if!丄.test(乵){return
0;}let mut d=佂{乧,丄,亘:[0;Q],乴:[0;Q],size:[0;Q],任:0,买:0,仒:0,};众(&mut d,乵);(d.买+d.仒)/4}fn 凐(l:&J,丂:C)->F{儨*(僐(l,1-丂)-僐(l,丂))}fn 偧(l:&J,丂:C)->F{if l.下(丂)+l.丢(丂)>=0{return
0;}倌(l,l.丈(丂)&l.丄(丂))}const 儁:F=15;const 兇:[F;2]=[3,1];const 充:[F;2]=[4,20];fn 凜(l:&J,丂:C)->[F;2]{let 丈=l.丈(丂)&l.丄(丂);[2,3].map(|丅|F::from((丈&l.似(丅)).count()))}fn
傼(l:&J,丂:C)->F{let[僇,凧]=凜(l,丂);let 偑=|丅:C|(3-兇[丅])*充[丅];-儁*僇+偑(0)*僇+偑(1)*凧}const 僵:F=0;const 僸:F=2;const 僷:F=100;fn 傲(亴:F)->F{if 亴<0{return 0;}僵+僸*亴.min(僷)/2}const
便:I=2;const 倫:F=2;const 倪:F=4;const 僺:I=3;fn 仟(l:&J,丂:C)->F{if 倫==0{return 0;}let 丵=l.map().valid;let mut 丈=G::T;for 丅 in 1..=僺.min(3){丈|=l.似(丅);}let 丈=丈&l.丈(丂)&l.丄(丂);let
mut 以=丵.世(l.丒(丂));let mut 亯=G::T;let mut 义=0;for 丛 in 1..=倪{以=(以|以.丏())&丵;let 亳=(丈&以).世(亯);义+=(丛-1)*F::from(亳.count());亯|=亳;}义+=倪*F::from(丈.世(亯).count());倫*义}const
儲:F=2;const 儯:O=9;const 儮:F=3;const 儰:M=false;const 儱:F=0;fn 侨(l:&J,丂:C)->F{凝(l,丂,(儲,儯,儮,儰,儱),)}fn 凝(l:&J,丂:C,(丞,上,亮,仐,備):(F,O,F,M,F),)->F{if 丞==0||l.乙()<上{return
0;}let 丵=l.map().valid;let mut 丈=l.丈(丂)&l.丄(丂)&l.似(1);if 仐{let mut 丼=l.丈(1-丂);for _ in 0..2{丼=(丼|丼.丏())&丵;}丈=丈.世(丼);}if 丈==G::T{return 0;}let 僀=l.乊(丂,1).世(l.丒(丂));let
凈=l.丒(丂)|僀;let mut 以=僀;let mut 亯=G::T;let mut 义=0;let mut 傚=0;for 丛 in 1..亮{以=(以|以.丏())&凈;let 亳=(丈&以).世(亯);义+=(丛-1)*F::from(亳.count());if 丛==1&&備!=0&&丂==l.両(){傚=F::from((亳&l.亍()).count());}亯|=亳;}义+=(亮-1)*F::from(丈.世(亯).count());丞*义+備*傚}const
偆:F=8;fn 乘(l:&J,丂:C)->(G,G){let 丄=l.丄(丂);let 从=丄&l.丒(1-丂).丏();let 书=l.书()&丄;(从,从&(书|书.丏()))}fn 働(l:&J,丂:C)->F{if 偆==0{return 0;}偆*F::from(乘(l,丂).1 .count())}const
侻:F=0;const 倧:I=1;const 倨:F=4;const 侼:F=0;const 倦:F=0;const 僬:O=14;const 僫:F=2;const 偅:F=0;const 兌:O=14;fn 优(l:&J,丂:C)->F{if 偅==0||l.乙()>兌{return 0;}let
严=为(l,l.丄(丂));let 业=为(l,l.丄(1-丂));let mut 仂=0;for c in l.map().valid.iter(){match 严[c].cmp(&业[c]){std::cmp::Ordering::Less=>仂+=1,std::cmp::Ordering::Greater=>仂-=1,std::cmp::Ordering::Equal=>{}}}偅*仂}struct
倩{valid:G,丿:G,丶:G,}thread_local!{static 僭:std::cell::RefCell<P<倩>> =const{std::cell::RefCell::new(None)};}fn 侔(l:&J)->(G,G){僭.with(|丁|{let mut 乒=丁.borrow_mut();let
丵=l.map().valid;if 乒.as_ref().is_none_or(|z|z.valid!=丵){let 伕=伕(l);let mut 丿=G::T;for c in 丵.iter(){if 伕[c]<=僫{丿.set(c);}}*乒=Some(倩{valid:丵,丿,丶:伐(l),});}乒.as_ref().map_or((G::T,G::T),|z|(z.丿,z.丶))})}fn
侕(l:&J,丂:C)->G{let 丄=l.丄(丂);let 书=l.书()&丄;(书|书.丏())&丄}fn 丟(l:&J,丂:C)->F{if(侻==0&&倨==0&&侼==0&&倦==0)||l.乙()>僬{return 0;}let(丿,丶)=侔(l);let mut 乶=0;if 侻!=0{let
严=为(l,l.丄(丂));let 业=为(l,l.丄(1-丂));let mut 仂=0;for c in 丿.iter(){let(a,b)=(严[c],业[c]);if a!=I::MAX&&a.saturating_add(倧)<=b{仂+=1;}else if b!=I::MAX&&b.saturating_add(倧)<=a{仂-=1;}}乶+=侻*仂;}let
丝=|乗:G|F::from(乗.count());let(主,业)=(l.丄(丂),l.丄(1-丂));乶+=倨*(丝(主&丿)-丝(业&丿));if 侼!=0{乶+=侼*(丝(侕(l,丂)&丿)-丝(侕(l,1-丂)&丿));}乶+=倦*(丝(主&丶)-丝(业&丶));乶}const 倢:F=4;const
倡:F=0;const 僧:F=4;const 僨:O=12;fn 円()->[G;2]{static 僦:std::sync::OnceLock<[G;2]> =std::sync::OnceLock::new();*僦.get_or_init(冇)}fn 冇()->[G;2]{let mut 万=[G::T;2];for
c in 0..Q{let(x,y)=((c%Y)as F,(c/Y)as F);if x-y>=倢{万[0].set(c);}else if y-x>=倢{万[1].set(c);}}万}fn 像(l:&J,丂:C)->F{let[a,b]=円();let 丄=l.丄(丂);F::from((丄&a).count().min((丄&b).count())).min(僧)}fn
内(l:&J,丂:C)->F{if 倡==0||l.乙()>僨{return 0;}倡*(像(l,丂)-像(l,1-丂))}const 倾:C=17;const 兏:[F;倾]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn
产(侪:F,伽:F)->F{if 伽==100{侪}else{侪*伽/100}}fn 兽(l:&J,丂:C)->F{兾(l,丂,&兏)}#[inline(always)]fn 兾(l:&J,丂:C,w:&[F;倾])->F{let 乼=[俴(l,丂,便),俴(l,1-丂,便),];let 側=倯==便;let
mut 俺=[G::T;2];let(丨,仑)=if 側{偮(l,丂,||{let(严,冴)=傈(l,丂,乼[0]);let(业,凥)=傈(l,1-丂,乼[1]);俺=[冴,凥];[严,业]})}else{兿(l,丂,乼)};let 傳=傲(仑[0])-傲(仑[1]);if l.丣().is_some(){return
丨+傳;}let mut 丨=丨+产(傳,w[6]);if w[..6].iter().any(|&x|x!=100){let 严=俾(l,丂);let 业=俾(l,1-丂);for i in 0..5{let 休=严[i]-业[i];丨+=产(休,w[i])-休;}let 傟=価(仑[0])-価(仑[1]);丨+=产(傟,w[5])-傟;}let(严,业)=if
側{(俺[1]&l.丄(丂),俺[0]&l.丄(1-丂),)}else{(仍(l,丂),仍(l,1-丂))};let 佬=F::from(业.count())-F::from(严.count());丨-侨(l,丂)+侨(l,1-丂)+产(-2*偧(l,丂)+2*偧(l,1-丂),w[7])+产(凐(l,丂),w[8])+产(傼(l,丂)-傼(l,1-丂),w[9],)+产(-仟(l,丂)+仟(l,1-丂),w[10])+产(儽*佬/4,w[11])+产(之(l,丂,严)-之(l,1-丂,业),w[12],)+产(働(l,丂)-働(l,1-丂),w[13])+产(丟(l,丂),w[14])+产(
优(l,丂),w[15])+产(内(l,丂),w[16])}struct 佉{侭:佊,丈:K<(O,C,[I;享])>,}impl 佉{fn new(l:&J)->佉{let 侭=佊::new(l);let 丈=l.亍().iter().filter_map(|丁|{let(丌,_)=l.仗(丁)?;let
乫=侭.key(l,丁)?;Some((丌,丁,伵(&乫)))}).collect();佉{侭,丈}}fn 傃(&self,l:&J,亃:&丰)->P<(乞,[I;享])>{let 丰::仨(L::五{丌,x,y})=亃 else{return None;};let&(_,上,p)=self.丈.iter().find(|u|u.0==*丌)?;let
两=C::from(*y)*Y+C::from(*x);Some((self.侭.kind(l,上,两),p))}fn 伵(&self,l:&J,亃:&丰)->I{self.傃(l,亃).map_or(0,|(乺,p)|p[乺 as C])}fn filter(&self,l:&J,k:C,也:&mut
Vec<丰>){也.retain(|亃|match self.傃(l,亃){Some((乺,p))=>{let 丽=冟(&p);丽.is_empty()||丽.iter().take(k).any(|&亩|亩==乺)}None=>true,});}}const 佷:C=1;const 儛:C=0;const
倝:P<C> =None;const 僟:亀=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亚{伟,佺,倣,}#[derive(Clone,Copy)]struct 使{亨:O,些:C,价:C,伍:亚,free:M,}const 儍:亀=1000.0;const
僩:佁=50;const 僿:亀=4000.0;const 僾:P<使> =Some(使{亨:100,些:2,价:2,伍:亚::伟,free:true,});const 儊:C=8*佷;const 儚:C=3*佷;const 儃:C=32*佷;const 儜:丩=300*佷 as 丩;const 僞:亀=0.75;const
僲:P<O> =Some(7);const 僰:M=false;const 僯:F=10;const 僱:O=6;const 俆:P<C> =None;const 俇:M=false;const 元:O=7;#[derive(Clone,Copy)]struct 乩{乬:P<乯>,乁:P<乯>,乡:P<乯>,亝:丩,}#[derive(Default)]struct
侄{三:K<L>,保:C,仌:丩,东:C,丬:C,停:C,亲:C,丨:P<F>,乕:M,傸:M,仵:C,}const 克:M=true;#[derive(Clone)]struct 亗{三:K<L>,佔:F,}struct 仜{三:K<L>,end:J,first:P<丩>,丘:P<K<亗>>,}type
伙=HashMap<丩,F,BuildHasherDefault<DefaultHasher>>;struct 伝{七:C,亏:M,limit:乩,仌:丩,伬:伙,仸:P<K<丰>>,侧:M,乣:P<仿>,伧:(C,C),}const 促:F=0;const 倕:M=true;const 僘:M=false;const
倔:P<I> =None;fn 兞(l:&J,东:&[亗],万:&mut Vec<丰>){if!倕&&倔.is_none(){return;}let 价=东.iter().map(|乥|乥.三.as_slice());兟(l,价,(倕,僘,倔),万,);}fn 兟<'a>(l:&J,价:impl Iterator<Item=&'a[L]>,(书,丏,丅):(M,M,P<I>),万:&mut
Vec<丰>,){let 七=l.両();let 主=l.丄(七);let mut 佗=G::T;for 乥 in 价{for 丗 in 乥{if let L::乏{x,y,..}|L::五{x,y,..}=*丗{let 丁=C::from(y)*Y+C::from(x);if 主.test(丁){佗|=G::丁(丁);}}}}if
佗.is_empty(){return;}let 丮=l.伆()&主;let 下=l.下(七);let 傡=|丗:L,万:&mut Vec<丰>|{if!万.iter().any(|a|a.三()==[丗]){万.push(丰::仨(丗));}};if 书&&下>=人&&l.久().伣(){let mut
且=佗;if 丏{且|=佗.丏();}for 丁 in(且&丮).世(l.map().么).iter(){let(x,y)=乮(丁);傡(L::亢{x,y},万);}}if let Some(丅)=丅.filter(|&丅|丅<=l.久().什()){if 下>=10*F::from(丅){for 丁
in(佗&丮).iter(){let(x,y)=乮(丁);傡(L::乏{丅,x,y},万);}}}}fn 俏(l:&mut J,三:&[L])->M{三.iter().all(|&丗|l.乖(丗))}fn 乫(三:&[L])->丩{let mut hash:丩=0xcbf29ce484222325;for
丗 in 三{let(乺,a,b,c)=match*丗{L::五{丌,x,y}=>(1,丩::from(丌),x,y),L::乏{丅,x,y}=>(2,丩::from(丅),x,y),L::付{x,y}=>(3,0,x,y),L::亢{x,y}=>(4,0,x,y),};let 伿=乺|a<<8|丩::from(b)<<40|丩::from(c)<<48;hash=(hash^伿).wrapping_mul(0x0100000001b3);}hash}fn
侅(乔:&J,乥:&[L])->J{let mut 丆=乔.clone();丆.伨();for&丗 in 乥{丆.乖(丗);}丆.伨();丆}fn 佞(l:&J)->P<K<L>>{let 七=l.両();let 与=U[1-七];let 伾=|乄:&J|乄.丣()==Some(井::亽(七));for
丁 in l.亍().iter(){if l.map().丛(丁,与)!=1{continue;}let Some((丌,_))=l.仗(丁)else{continue;};let(x,y)=乮(与);let 丗=L::五{丌,x,y};let mut 乄=l.clone();if 乄.乖(丗)&&伾(&乄){return
Some(vec![丗]);}}let 並=俗(l,与,l.下(七))?;let mut 乄=l.clone();(俏(&mut 乄,&並.三)&&伾(&乄)).then_some(並.三)}fn 傻(l:&J,丂:C,临:F)->M{let 不=偤(l,丂,l.丈(丂),U[1-丂]);不!=亂&&l.下(丂)+临*l.丢(丂)>=不}fn
傺(l:&J)->M{let 七=l.両();if 促==0||l.丣().is_some(){return false;}let mut 丆=l.clone();丆.伨();let 佫=丆.丣().is_none()&&佒(&丆,1-七,true,U[七])<=丆.下(1-七);!佫&&傻(l,七,促)}impl
伝{fn 偓(&self,乔:&J)->M{self.侧&&乔.丣()!=Some(井::亽(self.七))&&!傻(乔,self.七,促)}fn 亸(&self)->M{self.仌>=self.limit.亝||self.limit.乬.is_some_and(|t|乯::now()>=t)}fn
丨(&mut self,乔:&J,东:&[亗],俓:F)->F{self.仌+=1;self.侢(乔,东,俓)}fn 侢(&self,乔:&J,东:&[亗],俓:F)->F{if 乔.丣()==Some(井::亽(self.七)){return 传;}if 东.is_empty(){return self.value(乔);}let
mut 侯=F::MAX;for 乥 in 东{侯=侯.min(self.value(&侅(乔,&乥.三)));if 侯<=俓{break;}}侯}fn value(&self,l:&J)->F{let 住=兽(l,self.七);match&self.乣{Some(乣)if l.丣().is_none()=>住+乣.侪(l,self.七),_=>住,}}fn
互(&self,乵:&J,乀:&J)->P<佉>{let 冮=(俆.is_some()||俇)&&!self.亏&&乵.乙()>=元;冮.then(||佉::new(乀))}fn 偊(&self,也:&mut Vec<丰>){if let Some(乣)=&self.乣{for 侠 in&乣.仵{也.push(丰::亻(侠.clone()));}}}#[allow(clippy::too_many_arguments)]fn
冸(&mut self,乀:&J,伦:F,也:&[丰],丽:&[(F,C)],亅:&mut[M],东:&[亗],伩:&mut 伙,俭:M,)->(P<(C,J,F)>,M){let mut 丑=None;let mut 侈=伦;for&(侜,丐)in 丽{if 亅[丐]{continue;}if 俭&&侜!=F::MAX&&侜<=侈-伦{return(丑,true);}if
self.亸(){return(丑,false);}亅[丐]=true;let 三=也[丐].三();let mut 丆=乀.clone();if!俏(&mut 丆,三)||self.偓(&丆){伩.insert(乫(三),F::MIN/4);continue;}let 丨=self.丨(&丆,东,侈);伩.insert(乫(三),丨-伦);if
丨>侈{侈=丨;丑=Some((丐,丆,丨));}}(丑,false)}fn 侊(&mut self,乵:&J,东:&[亗],低:&[丩],兢:M)->仜{let 一=self;let mut 亜=None;let mut 乀=乵.clone();let mut 三=K::new();let mut
伦=一.丨(&乀,东,F::MIN);let mut 伩=伙::default();let mut 也=K::new();let mut 丽=K::new();while 乀.丣().is_none()&&!一.亸(){if 三.is_empty()&&兢{match&一.仸{Some(仸)=>也.clone_from(仸),None=>{偶(&乀,&mut
也);if let Some(乣)=一.乣.as_ref().filter(|g|g.傓){也.push(丰::亻(乣.丙.clone()));}一.偊(&mut 也);一.仸=Some(也.clone());}}}else{偶(&乀,&mut 也);一.偊(&mut 也);}兞(&乀,东,&mut
也);let 互=一.互(乵,&乀);if let(Some(互),Some(k))=(&互,俆){互.filter(&乀,k,&mut 也);}丽.clear();for(丐,亃)in 也.iter().enumerate(){let k=乫(亃.三());let 侜=伩.get(&k).or(一.伬.get(&k)).copied();丽.push((侜.unwrap_or(F::MAX),丐));}match
互.as_ref().filter(|_|俇){Some(互)=>{let 傠:K<I> =也.iter().map(|a|互.伵(&乀,a)).collect();丽.sort_by(|a,b|{(b.0 .cmp(&a.0)).then(傠[b.1].cmp(&傠[a.1])).then(a.1
.cmp(&b.1))});}None=>丽.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1))),}let mut 亅=vec![false;也.len()];if 三.is_empty(){for(丐,亃)in 也.iter().enumerate(){亅[丐]=低.contains(&乫(亃.三()));}}let
mut 丑=None;for 俭 in[true,false]{let(乢,凓)=一.冸(&乀,伦,&也,&丽,&mut 亅,东,&mut 伩,俭,);丑=乢;if 丑.is_some()||!凓{break;}}let Some((丐,丆,丨))=丑 else{break;};if 三.is_empty(){亜=Some(乫(也[丐].三()));}三.extend_from_slice(也[丐].三());乀=丆;伦=丨;}for(k,乜)in
伩{let 偻=一.伬.entry(k).or_insert(乜);*偻=(*偻).max(乜);}仜{三,end:乀,first:亜,丘:None,}}fn 价(&self,乔:&J)->K<K<L>>{let mut 丆=乔.clone();丆.伨();let mut 万=K::new();if
丆.丣().is_some(){return 万;}let 亏=丆.両();let 下=丆.下(亏);if let Some(並)=俗(&丆,U[self.七],下){万.push(並.三);}for 丷 in 偦(&丆,倛+儛,下,儚){万.push(丷.三);}let mut 偸=K::new();册(&丆,&mut
偸);万.push(偸);let mut 业=伝{七:亏,亏:true,limit:乩{亝:儜,..self.limit},仌:0,伬:伙::default(),仸:None,侧:false,乣:None,伧:(0,0),};万.push(业.侊(&丆,&[],&[],true).三);万.retain(|三|!三.is_empty());万}fn
偌(&self,乔:&J)->K<亗>{self.价(乔).into_iter().map(|三|{let 佔=self.value(&侅(乔,&三));亗{三,佔}}).collect()}fn 亲(&mut self,乵:&J,亃:&丰,东:&[亗])->P<仜>{let mut 乛=乵.clone();if!俏(&mut
乛,亃.三())||self.偓(&乛){return None;}self.仌+=1;let 乲=self.侊(&乛,东,&[],false);let mut 三=亃.三().to_vec();三.extend_from_slice(&乲.三);Some(仜{三,end:乲.end,first:Some(乫(亃.三())),丘:None,})}fn
余(&self,丙:&仜,东:&[亗])->F{let 丨=self.侢(&丙.end,东,F::MIN);match&丙.丘{Some(丘)if!丘.is_empty()=>丨.min(self.侢(&丙.end,丘,F::MIN)),_=>丨,}}}impl 伝{fn 兰(&mut self,丬:&[仜],争:&[P<F>],东:&[亗],(乾,亊):(P<C>,C),丠:乩,乕:&mut
事,)->P<C>{let 乾=乾?;let 凍=|丐:C|争[丐].unwrap_or(F::MIN);let mut 丽:K<C> =(0..丬.len()).collect();丽.sort_by_key(|&丐|std::cmp::Reverse(凍(丐)));let mut 些:K<C> =丽.into_iter().take(亊).collect();if!些.contains(&乾){些.push(乾);}let
mut 亿:K<K<J>> =K::new();for&丐 in&些{let 丙=&丬[丐];let mut 傴=K::new();if 丙.end.丣().is_none(){let mut 乑:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乥 in
东.iter().chain(丘){if!乑.contains(&乥.三.as_slice()){乑.push(&乥.三);傴.push(侅(&丙.end,&乥.三));}}}亿.push(傴);}let 乶:C=亿.iter().map(K::len).sum();self.伧=(些.len(),乶);let
mut 乱=乶;let mut 丑:P<(F,M,C)> =None;for(乤,&丐)in 些.iter().enumerate(){let mut 乡=if 亿[乤].is_empty(){self.余(&丬[丐],东)}else{F::MAX};for 伍 in&亿[乤]{let 中=self.写(伍,丠,乱,乕);乱-=1;乡=乡.min(中);}let
乫=(乡,丐==乾,std::cmp::Reverse(乤));let 俑=丑.is_none_or(|(d,t,r)|乫>(d,t,std::cmp::Reverse(r)));if 俑{丑=Some((乡,丐==乾,乤));}}丑.map(|(_,_,乤)|些[乤])}fn 写(&self,l:&J,丠:乩,乱:C,乕:&mut
事,)->F{if l.丣().is_some(){return self.value(l);}let 亨=乱.max(1);let 估=match 丠.乡{Some(乡)=>{let 于=乯::now();let 伖=乡.saturating_duration_since(于).div_f64(亨
as 亀);乩{乬:Some(于+伖.mul_f64(0.6)),乁:Some(于+伖),乡:None,亝:丩::MAX,}}None=>乩{乬:None,乁:None,乡:None,亝:(丠.亝/亨 as 丩).max(1),},};let 丹=倉(l,估,乕,None,(None,None));丹.丨.unwrap_or_else(||self.value(l))}}fn
军(丠:乩,亨:O)->乩{let 于=乯::now();let 休=亀::from(亨)/100.0;let 丷=|t:乯|于+t.saturating_duration_since(于).mul_f64(休);乩{乬:丠.乬.map(丷),乁:丠.乁.map(丷),乡:None,亝:(佁::from(丠.亝)*佁::from(亨)/100).max(1)as
丩,}}impl 伝{fn 农(&self,丬:&[仜],争:&[P<F>],东:&[亗],(乾,乳):(P<C>,使),(仏,乕):(乩,&mut 事),)->P<C>{let 乾=乾?;let 亴=Duration::from_secs_f64(僿/1e6*侫().min(100.0),);let
仏=乩{乁:仏.乁.map(|乁|乁.checked_sub(亴).unwrap_or(乁)),..仏};let 乺=if 乳.伍==亚::佺{亚::佺}else{亚::伟};let mut 丽:K<C> =(0..丬.len()).filter(|&丐|丐!=乾&&争[丐].is_some()).collect();丽.sort_by_key(|&丐|std::cmp::Reverse(争[丐]));let
些:K<C> =std::iter::once(乾).chain(丽).take(乳.些.max(1)).collect();let mut 亿:K<K<J>> =K::new();for&丐 in&些{let 丙=&丬[丐];let mut 仔:K<(F,J)> =K::new();if 丙.end.丣().is_none(){let
mut 乑:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乥 in 东.iter().chain(丘){if!乑.contains(&乥.三.as_slice()){乑.push(&乥.三);let 乛=侅(&丙.end,&乥.三);仔.push((self.value(&乛),乛));}}}仔.sort_by_key(|(佔,_)|*佔);仔.truncate(乳.价.max(1));亿.push(仔.into_iter().map(|(_,乛)|乛).collect());}let
乶:C=亿.iter().map(K::len).sum();let 凮=if 乳.free{佁::from(仏.亝)*僩/100}else{佁::from(仏.亝)*佁::from(100-乳.亨.min(100))/100};let 冥=Duration::from_secs_f64(儍/1e6*侫().min(100.0),);let
兹=(凮/乶.max(1)as 佁).max(1)as 丩;let mut 乱=乶;let mut 丑:P<(F,M,C)> =None;for(乤,&丐)in 些.iter().enumerate(){let mut 乡=if 亿[乤].is_empty(){self.余(&丬[丐],东)}else{F::MAX};let
偱=|乱:C|match 仏.乁{Some(乁)if 乳.free=>{乁.saturating_duration_since(乯::now()).div_f64(乱.max(1)as 亀)>=冥}_=>true,};let mut 乺=乺;let mut 偞=true;if 乳.free&&乺==亚::伟&&!亿[乤].is_empty()&&!偱(乱){if
乳.伍==亚::倣{乺=亚::佺;}else if 乤==0{return None;}else{乱-=亿[乤].len();continue;}}for 伍 in&亿[乤]{if 仏.乁.is_some_and(|乁|乯::now()>=乁){return 丑.map(|(_,_,乤)|些[乤]);}if
乺==亚::伟&&!偱(乱){偞=false;乱-=1;continue;}let mut 估=乩{乬:None,乁:None,乡:None,亝:兹,};if let Some(乁)=仏.乁{let 于=乯::now();let 伖=乁.saturating_duration_since(于).div_f64(乱.max(1)as
亀);let 乬=if 乺==亚::伟{0.6}else{0.9};估.乬=Some(于+伖.mul_f64(乬));估.乁=Some(于+伖);估.亝=丩::MAX;}let 中=self.冚(伍,乺,估,乕);乱-=1;乡=乡.min(中);}if!偞{if 乤==0{return None;}continue;}let
乫=(乡,丐==乾,std::cmp::Reverse(乤));let 俑=丑.is_none_or(|(d,t,r)|乫>(d,t,std::cmp::Reverse(r)));if 俑{丑=Some((乡,丐==乾,乤));}}丑.map(|(_,_,乤)|些[乤])}fn 冚(&self,l:&J,乺:亚,丠:乩,乕:&mut
事)->F{if l.丣().is_some(){return self.value(l);}match 乺{亚::伟=>{let 丹=倉(l,丠,乕,None,(None,None));丹.丨.unwrap_or_else(||self.value(l))}亚::佺|亚::倣=>{if 佞(l).is_some(){return
传;}let mut 乆=伝{七:self.七,亏:false,limit:丠,仌:0,伬:伙::default(),仸:None,侧:傺(l),乣:None,伧:(0,0),};let 丙=乆.侊(l,&[],&[],true);乆.侢(&丙.end,&[],F::MIN)}}}}fn 傄(丬:&[仜],乔:&J)->P<K<亗>>{丬.iter().find(|p|p.丘.is_some()&&p.end.凌(乔)).and_then(|p|p.丘.clone())}fn
凅(乢:&[亗],东:&mut Vec<亗>)->M{let 习:K<_> =东.iter().map(|r|r.三.clone()).collect();for 乥 in 乢{if 东.iter().any(|r|r.三==乥.三){continue;}东.push(乥.clone());}东.sort_by_key(|乥|乥.佔);东.truncate(儊);东.iter().map(|r|&r.三).ne(&习)}fn
倈(l:&J,丠:乩,乕:&mut 事)->侄{僁(l,丠,乕,None)}fn 僁(l:&J,丠:乩,乕:&mut 事,乣:P<仿>,)->侄{倉(l,丠,乕,乣,(倝,僾))}fn 倉(l:&J,丠:乩,乕:&mut 事,乣:P<仿>,(乡,乳):(P<C>,P<使>),)->侄{let 七=l.両();let
mut 丹=侄::default();if l.丣().is_some(){return 丹;}if let Some(三)=佞(l){丹.三=三;丹.丨=Some(传);return 丹;}let 个=|亨:亀|match(丠.乬,丠.乁){(Some(乬),Some(乁))=>Some(乬+(乁-乬).mul_f64(亨)),_=>None,};if
僲.is_some_and(|丕|l.乙()>=丕){乕.end();}if 乕.冼(l){let 三=乕.丕(l,个(0.4));let 兡=三.iter().any(|丗|{matches!(丗,L::乏{..}|L::付{..}|L::亢{..})});let 仟=僰&&!兡&&l.乙()>=僱&&l.下(七)>=僯;if!仟{丹.乕=true;丹.三=三;return
丹;}乕.end();}let 仏=丠;let 丠=乳.filter(|乳|!乳.free).map_or(丠,|乳|军(丠,乳.亨));let 个=|亨:亀|match(丠.乬,丠.乁){(Some(乬),Some(乁))=>Some(乬+(乁-乬).mul_f64(亨)),_=>None,};let
mut 乆=伝{七,亏:false,limit:乩{乬:个(僞),..丠},仌:0,伬:伙::default(),仸:None,侧:傺(l),乣,伧:(0,0),};let mut 东=K::new();let mut 丬:K<仜> =K::new();let mut 低=K::new();let mut
侏=false;let mut 亲:K<丰> =K::new();let mut 乍=乆.乣.as_ref().filter(|g|g.start).map(|g|丰::亻(g.丙.clone()));while 丹.保<儃&&(丬.is_empty()||!乆.亸()){let 倃=match 乍.take(){Some(亃)=>乆.亲(l,&亃,&东),None=>None,};let
丙=if let Some(丙)=倃{丙}else if 侏{let Some(亃)=亲.pop()else{break;};match 乆.亲(l,&亃,&东){Some(丙)=>丙,None=>continue,}}else{乆.侊(l,&东,&低,true)};丹.保+=1;let 傫=丬.iter().any(|p|p.三==丙.三);let
亜=丙.first;let 傷=乆.亸();let mut 丙=丙;let mut 傍=false;if!傷&&!傫{let 乢=傄(&丬,&丙.end).unwrap_or_else(||乆.偌(&丙.end));傍=凅(&乢,&mut 东);丙.丘=Some(乢);}if!傫{丬.push(丙);}if
傷{break;}if!傍&&!侏{match 亜{Some(亜)=>低.push(亜),None=>{侏=true;亲=乆.仸.clone().unwrap_or_default();亲.retain(|a|!低.contains(&乫(a.三())));let 互=乆.互(l,l);if let(Some(互),Some(k))=(&互,俆){互.filter(l,k,&mut
亲);}let 乜=|a:&丰|{乆.伬.get(&乫(a.三())).copied().unwrap_or(F::MIN)};match 互.as_ref().filter(|_|俇){Some(互)=>{亲.sort_by_key(|a|(乜(a),互.伵(l,a)));}None=>亲.sort_by_key(乜),}}}}}let
兼=!乆.亸();丹.亲=C::from(侏);丹.仌=乆.仌;丹.东=东.len();丹.丬=丬.len();let 仰=||丠.乁.is_some_and(|t|乯::now()>=t);let mut 争:K<P<F>> =vec![None;丬.len()];for 丐 in(0..丬.len()).rev(){if
丐+1<丬.len()&&仰(){break;}争[丐]=Some(乆.余(&丬[丐],&东));}let 伒=|争:&[P<F>]|{let mut 丑:P<(F,C)> =None;for(丐,丨)in 争.iter().enumerate().rev(){if let Some(丨)=*丨{if
丑.is_none_or(|(亩,_)|丨>亩){丑=Some((丨,丐));}}}丑};let mut 丑=伒(&争);乆.limit.乬=丠.乁;while let Some((_,丐))=丑{if!克||丬[丐].丘.is_some()||仰(){break;}let 乢=傄(&丬,&丬[丐].end).unwrap_or_else(||乆.偌(&丬[丐].end));丬[丐].丘=Some(乢);丹.停+=1;争[丐]=Some(乆.余(&丬[丐],&东));丑=伒(&争);}if
let Some(乳)=乳.filter(|乳|!乳.free||兼){let 乾=丑.map(|(_,丐)|丐);let 俛=乆.农(&丬,&争,&东,(乾,乳),(仏,乕));if let Some(丐)=俛{丑=Some((争[丐].unwrap_or(F::MIN),丐));}}else if
let Some(亊)=乡{let 倃=乯::now();for(丐,丨)in 争.iter_mut().enumerate(){丨.get_or_insert_with(||乆.余(&丬[丐],&东));}丑=伒(&争);let 乾=丑.map(|(_,丐)|丐);let 俟=乆.兰(&丬,&争,&东,(乾,亊),丠,乕);if
let Some(丐)=俟{丑=Some((争[丐].unwrap_or(F::MIN),丐));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",l.乙(),乆.伧.0,乆.伧.1,I::from(俟.is_some()&&俟!=乾),倃.elapsed().as_secs_f64()*1000.0);}丹.丨=丑.map(|(丨,_)|丨);if
let Some((_,丐))=丑{丹.傸=乆.乣.as_ref().is_some_and(|g|!g.丙.is_empty()&&丬[丐].三.starts_with(&g.丙));丹.仵=乆.乣.as_ref().map_or(0,|g|{g.仵.iter().filter(|p|p.iter().all(|c|丬[丐].三.contains(c))).count()});let
mut 专=l.clone();for&丗 in&丬[丐].三{if 专.乖(丗){丹.三.push(丗);}}}丹}fn 冻(丠:&dyn Fn(乯,O)->乩,mut 乕:事,俬:impl BufRead,侞:impl Write,)->Result<(),九>{let mut 仕=佇::default();临(俬,侞,|伭,亹,丕,乍|match
J::read(伭,亹,仈::侴,丕){Ok(l)=>{let 亦=乣(&l,&mut 仕);let 丹=match 亦{Some(乣)=>{僁(&l,丠(乍,丕),&mut 乕,Some(乣))}None=>倈(&l,丠(乍,丕),&mut 乕),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丕,丹.保,丹.仌,丹.东,丹.停,丹.亲,I::from(丹.傸),丹.仵,乍.elapsed());兕(&丹.三)}Err(伇)=>{eprintln!("plan: cannot read the input: {}"
,伇);"WAIT".to_string()}},)}const 儑:P<F> =None;const 兊:M=false;#[derive(Clone,Copy,PartialEq)]enum 但{侶,亪,}#[derive(Clone,Copy)]struct 仛{丁:C,kind:但,伌:M,value:F,}fn
亇(l:&J,丂:C)->K<仛>{冭(l,丂,兊)}fn 冭(l:&J,丂:C,凟:M)->K<仛>{let(丿,丶)=侔(l);let(主,业)=(l.丄(丂),l.丄(1-丂));let(佖,伅)=(为(l,主),为(l,业));let 住=佡(l,&佖,&佖,&伅);let mut 万=K::new();for
丁 in(丿|丶).iter(){let 俠=为(l,G::丁(丁));let 伌=主.test(丁);let 中=if 凟{佡(l,&佖,&俠,&伅)-佡(l,&伅,&俠,&佖)}else if 伌{let 僒=为(l,冈(主,丂,丁));住-佡(l,&僒,&僒,&伅)}else{佡(l,&佖,&俠,&伅)-住};万.push(仛{丁,kind:if
丶.test(丁){但::侶}else{但::亪},伌,value:中,});}万.sort_by_key(|o|(-o.value,o.kind!=但::侶,o.丁));万}fn 佡(l:&J,a:&[I;Q],g:&[I;Q],b:&[I;Q])->F{let mut n=0;for c in l.map().valid.iter(){let
d=a[c].min(g[c]);if d!=I::MAX&&d<b[c]{n+=1;}}n}fn 亯(亇:&[仛])->K<仛>{亇.iter().filter(|o|o.value>=儑.unwrap_or(1)).copied().collect()}fn 冈(丄:G,丂:C,丁:C)->G{let
乲=丄.世(G::丁(丁));let mut 乐=G::丁(U[丂])&乲;loop{let 丆=乐|(乐.丏()&乲);if 丆==乐{return 乐;}乐=丆;}}const 偀:F=10;const 儏:F=100;#[derive(Clone,Copy)]enum 佼{佋(O),乏(C),}#[derive(Clone,Copy)]struct
亡{临:O,俪:佼,}#[derive(Clone,Copy)]struct 佈{丁:C,ours:P<亡>,依:P<亡>,theirs:P<亡>,亴:F,}fn 凁(l:&J,丂:C,亇:&[仛])->K<佈>{let mut 万=K::new();for 乃 in 亇.iter().filter(|o|!o.伌){let
丁=乃.丁;let(况,依)=偍(l,丂,丁);let 严=丑(况,依);let(凤,凣)=偍(l,1-丂,丁);let 业=丑(凤,凣);let 临=|a:P<亡>|a.map_or(儏,|a|F::from(a.临));万.push(佈{丁,ours:严,依,theirs:业,亴:临(业)-临(严),});}万}fn
丑(令:P<亡>,佯:P<亡>)->P<亡>{match(令,佯){(Some(u),Some(t))=>Some(if t.临<u.临{t}else{u}),(u,t)=>u.or(t),}}fn 偍(l:&J,乇:C,丁:C)->(P<亡>,P<亡>){let 丯=l.map();let mut
令:P<亡> =None;for 上 in l.丈(乇).iter(){let d=丯.丛(上,丁);let Some(丌)=l.亠(上)else{continue;};if d!=I::MAX&&令.is_none_or(|u|O::from(d)<u.临){令=Some(亡{临:O::from(d),俪:佼::佋(丌),});}}let
下=l.下(乇)+if 乇==l.両(){0}else{l.丢(乇)};let 侮=match(下,l.丢(乇)){(下,_)if 下>=偀=>Some(0),(_,丢)if 丢<=0=>None,(下,丢)=>Some((偀-下+丢-1)/丢),};let mut 佯:P<亡> =None;if let
Some(侮)=侮{let 亓=l.丄(乇).丏()&丯.valid&l.乊(乇,1);for 上 in 亓.iter(){let d=丯.丛(上,丁);if d!=I::MAX&&佯.is_none_or(|t|1+侮 as O+O::from(d)<t.临){佯=Some(亡{临:1+侮 as O+O::from(d),俪:佼::乏(上),});}}}(令,佯)}const
偁:F=10;#[derive(Default)]struct 佇{傒:BTreeMap<O,C>,}#[derive(Default)]struct 仪{伉:K<(O,C)>,仇:K<(C,C)>,back:K<O>,}fn 伤(l:&J,丂:C,亇:&[仛],伔:&[佈],东:&mut 佇,)->仪{偎(l,丂,亇,伔,东,l.丈(丂))}fn
偎(l:&J,丂:C,亇:&[仛],伔:&[佈],东:&mut 佇,俢:G,)->仪{let 丯=l.map();let 丈:BTreeMap<O,C> =(l.丈(丂)&俢).iter().filter_map(|c|l.亠(c).map(|丌|(丌,c))).collect();let mut 丫:K<(仛,佈)>
=K::new();for o in 亯(亇).into_iter().filter(|o|!o.伌){if let Some(r)=伔.iter().find(|r|r.丁==o.丁){if r.ours.is_some()&&r.亴>=0{丫.push((o,*r));}}}丫.sort_by_key(|(o,r)|{(-o.value,o.kind!=但::侶,r.ours.map_or(O::MAX,|a|a.临),o.丁,)});let
乓=|令:O,丟:C|O::from(丯.丛(丈[&令],丟));let 傀=|亾:&BTreeMap<C,O>,佦:&BTreeSet<O>,丌:O|{佦.contains(&丌)||亾.values().any(|&u|u==丌)};let mut 亾:BTreeMap<C,O> =BTreeMap::new();for(&丌,&丟)in&东.傒{if
丈.contains_key(&丌)&&丫.iter().any(|(o,_)|o.丁==丟)&&!亾.contains_key(&丟){亾.insert(丟,丌);}}let mut 佦:BTreeSet<O> =BTreeSet::new();for(o,_)in&丫{let Some(&傂)=亾.get(&o.丁)else{continue;};let
俵=丈.keys().copied().filter(|&丌|!傀(&亾,&佦,丌)).map(|丌|(乓(丌,o.丁),丌)).filter(|&(d,_)|d!=O::from(I::MAX)).min();if let Some((d,丌))=俵{if d<乓(傂,o.丁){佦.insert(傂);亾.insert(o.丁,丌);}}}let
mut 仇=K::new();for(o,r)in&丫{if 亾.contains_key(&o.丁){continue;}let 丮=丈.keys().copied().filter(|&丌|!傀(&亾,&佦,丌)).map(|丌|(乓(丌,o.丁),丌)).filter(|&(d,_)|d!=O::from(I::MAX)).min();let
僉=丮.map(|(d,_)|F::from(d));let 侬=r.依.and_then(|t|match t.俪{佼::乏(丁)if l.下(丂)-偁*仇.len()as F>=偁&&!仇.iter().any(|&(c,_)|c==丁)=>{Some((丁,F::from(t.临)))}_=>None,});let
僅=侬.map(|(_,t)|t);let 僊=match(僉,僅){(Some(u),Some(t))=>t<u,(None,Some(_))=>true,_=>false,};let 俛=if 僊{僅}else{僉};let Some(临)=俛 else{continue;};if r.theirs.map_or(100,|a|F::from(a.临))<临{continue;}match(僊,侬,丮){(true,Some((丁,_)),_)=>仇.push((丁,o.丁)),(false,_,Some((_,丌)))=>{亾.insert(o.丁,丌);}_=>{}}}let
mut 万=仪{仇,..仪::default()};for(o,_)in&丫{if let Some(&丌)=亾.get(&o.丁){万.伉.push((丌,o.丁));}}万.back=l.丈(丂).iter().filter_map(|c|l.亠(c)).filter(|丌|!万.伉.iter().any(|&(u,_)|u==*丌)).collect();万.back.sort_unstable();东.傒=万.伉.iter().copied().collect();万}const
偂:F=10;fn 做(l:&J,丂:C,丌:O)->P<C>{l.丈(丂).iter().find(|&c|l.亠(c)==Some(丌))}fn 傶(l:&J,丂:C,上:C,丟:C)->K<C>{let 丯=l.map();let 亳=丯.丛(上,丟);if 亳==I::MAX||亳==0{return
K::new();}let mut 万:K<C> =(G::丁(上).丏()&丯.valid).iter().filter(|&n|丯.丛(n,丟)<亳).collect();万.sort_by_key(|&n|(l.丒(丂).test(n),n));万}fn 介(专:&mut J,万:&mut Vec<L>,丗:L)->M{let
傔=专.乖(丗);if 傔{万.push(丗);}傔}#[derive(Clone,Copy)]struct 伜{俼:M,guard:I,偯:M,傪:M,}fn 仵(l:&J,仕:&仪,亙:伜)->K<K<L>>{let mut 万=K::new();for&(丌,丟)in&仕.伉{let 冲=仪{伉:vec![(丌,丟)],..仪::default()};let
侠=傹(l,&冲,伜{俼:false,..亙},);if!侠.is_empty(){万.push(侠);}}万}fn 丞(专:&J,丌:O,上:C,两:C,仍:M,亙:伜,)->P<K<L>>{let 丂=专.両();let mut 乄=专.clone();let mut 三=K::new();let(x,y)=乮(两);if!介(&mut
乄,&mut 三,L::五{丌,x,y}){return None;}if 仍&&亙.guard!=0{let(伊,伋)=乮(上);let 仐=if 亙.guard==1{L::亢{x:伊,y:伋}}else{L::乏{丅:1,x:伊,y:伋,}};if!介(&mut 乄,&mut 三,仐){return
None;}}if 亙.傪&&佫(&乄,丂)>佫(专,丂){return None;}Some(三)}fn 傹(l:&J,仕:&仪,亙:伜)->K<L>{let 丂=l.両();let 丯=l.map();let mut 专=l.clone();let mut 万=K::new();let 串=串(l,1-丂);let
mut 乱:K<(O,C)> =K::new();for&(丌,丟)in&仕.伉{let Some(上)=做(&专,丂,丌)else{continue;};if!专.亍().test(上){continue;}let 仍=串.test(上);for 两 in 傶(&专,丂,上,丟){if let Some(三)=丞(&专,丌,上,两,仍,亙){for
丗 in&三{专.乖(*丗);}if 仍&&亙.guard==0{乱.push((丌,上));}万.extend(三);break;}}}for&(丌,丟)in&仕.伉{if 专.下(丂)<偂{break;}let Some(个)=做(&专,丂,丌)else{continue;};let 兛=乱.iter().find(|&&(u,_)|u==丌).map(|&(_,c)|c);let
且=match 兛{Some(丁)if 亙.偯=>vec![丁],_=>傶(&专,丂,个,丟),};for 两 in 且{let(x,y)=乮(两);if 介(&mut 专,&mut 万,L::乏{丅:1,x,y}){break;}}}if 亙.俼{for&(_,丟)in&仕.仇{if 专.下(丂)<偂{break;}let
亓=专.丄(丂).丏()&丯.valid;let mut 且:K<C> =亓.iter().filter(|&c|丯.丛(c,丟)!=I::MAX).collect();且.sort_by_key(|&c|(丯.丛(c,丟),c));for 两 in 且{let(x,y)=乮(两);if 介(&mut
专,&mut 万,L::乏{丅:1,x,y}){break;}}}}万}const 偃:I=0;const 允:I=1;const 倰:F=0;const 儒:M=false;const 僮:I=0;const 僤:M=false;const 儥:M=false;const 僖:M=false;const
僪:O=7;const 兄:O=14;const 儭:M=偃!=0||倰!=0;struct 仿{丙:K<L>,傓:M,start:M,仵:K<K<L>>,亇:K<(C,F,F)>,伶:F,}impl 仿{fn 侪(&self,l:&J,丂:C)->F{if self.伶==0{return 0;}let(主,业)=(l.丄(丂),l.丄(1-丂));let
mut 乶=0;for&(丁,中,仃)in&self.亇{乶+=if 主.test(丁){中}else if 业.test(丁){-中}else{仃};}self.伶*乶/4}}fn 乣(l:&J,东:&mut 佇)->P<仿>{let 于=l.乙();if!儭||!(僪..=兄).contains(&于)||l.丣().is_some(){return
None;}冏(l,东,儧)}#[derive(Clone,Copy)]struct 侃{仱:I,亙:伜,俐:M,伶:F,俹:M,}const 儧:侃=侃{仱:偃,亙:伜{俼:允==2,guard:僮,偯:僤,傪:儥,},俐:僖,伶:倰,俹:儒,};fn 冏(l:&J,东:&mut 佇,乌:侃)->P<仿>{let
侃{仱,亙,俐,伶,俹,}=乌;let 丂=l.両();let 亇=亇(l,丂);let 伔=凁(l,丂,&亇);let 仕=if 俐{let 俢=l.丈(丂).世(串(l,1-丂));偎(l,丂,&亇,&伔,东,俢)}else{伤(l,丂,&亇,&伔,东)};let 丙=if 仱!=0{傹(l,&仕,亙)}else{K::new()};let
亯=亯(&亇);let 凢=亯.iter().map(|o|{let 亴=伔.iter().find(|r|r.丁==o.丁).map_or(0,|r|r.亴.clamp(-1,1));let 仃=if 俹{o.value*亴}else{0};(o.丁,o.value,仃)}).collect();let
冷=if 仱&4!=0{仵(l,&仕,亙)}else{K::new()};Some(仿{仵:冷,傓:!丙.is_empty()&&仱&1!=0,start:!丙.is_empty()&&仱&2!=0,丙,亇:凢,伶,})}const 儻:&str="׳椮浦粜顯漏煵波螲〴ꁜ却⬖ﾊ瀄颡뷻쓓퟊㧉鵃ꨠ渠诡懕豐퀊틞ⴂ⦃맷꽩灹칁쿜埓㞄뾢ῂए蕰穱茄⻯逎黷䒌䝷㐺亮φ䨋ᢞꦏ㠬Տᜅ᷊Ⴒ꺬뱌蔆悸ቝ蘱ꅺ쏉묇踗榴뾵碴ꀊ˯᮴莈繄探ꉷ襩鋊㍄탊赍䮟ᳺ囔ᬡ狮죇ꥻ镵葛⤈齢⸫ءؚ矹쭐쨒걕钣有㔑畳짉谶漰᷄纼뜺剷Ĩ翾쳉鍞ꋤ`柫볘뇣駟氯襟弸僸洂౓먨৛罆쯙㒫銷驯Ღ꽖據䋉ྏ护뷨䌞鎡篻ꦆ轛ડ蹮ኌ팱眄얜ƻ㖪ࣩ樖讞魞컙旻ꯚ찧鳄㯹ť캹剪詨댯画帙᪒爠盭늓ਲ켃ࢪ琳ೡ懊吾᭹睆줾䡋獙㴉봂➜삜푎郆થ괬⿬ṓ悊ឩ堤湹潰੬뻹틫⭸耣ધᔉﴱ垭䯁걙ꊒ边氤Ƭử㵒觷쉴䏉宎患䭟숾嗏橣Ⱃ鼼廚鮒鍶ⷭ求㻅穻빃咤㸱皪䑲ﾃ穔︓컝됶㜰ぅ妼梩鮯ਚ梣닏謏척漥⇽阔ﬞ廧䋐旟昛ಉ⬉㤀픲㒒薑间砰闈䛌Ĳ올媯ᩩ泈朡㕵饚ו䜛熋谷➭쌳떾쉻暻䒭ꅵࣳ᡺顗䎞᳃习뺰⡻樸❲笞ẟ㩴⛐䱿뽆喞ﰘ袃涸泮Ḇ㕴គ＂₶㑮툀혣힓ᤀ繨ᑧ벳娘ⲧ렎⃽䦖˺ಆ殜涝齫ף茒ꚙ䙫ꤖ諓此≕봤∲㣾㹥팤ྟ펀ᜱ荬犅䊠鲎셎㯢똺㣫쵵ⷍ绕뙁ඍ㾞톴骨Ӛ널㞼쫄貶㐍ᘇ㼮퓌㨚婠䦇⩣ǜ႑譇瘺䟖煦䠷۠ђⲤꬣ镯挎䒎좿ᙼ㷹꣊⮐槢뉷ຣ힥䶏ꄈ睍Ꮷሮ䎽㩭굗彦橞䆨❡ᡵ澭䭼ꦅ宒鐸옖回雸岟礔錯Ż⺾⢸꾻䪖턉᧟떞醌ꓘ힓ⴔᒒ鞙睼쥟ꐼࣾ쾄Āħ؁몱▏ꄧ䑎㳨獼뷮ꎀ찿ﰈ厓਌珜ⲵ啫뻫灕湘ⲓ㜓曩ẋ燛絣瑭㣽鳮〮羌鏥∶˞琓੆걄⋰㲉ᮩ햀涣瑏渐骩᳦谊뽬⾅浇થ⴨Ą釔틯ꁶ캫㐜㇓Ό灕妚ꎆꁦ袈粹旯䆿鎮矛뙰첦䫳ꆍ薿馻Ⴤ徚ꁍ窳ꮌ轞ɕ⠸ꗤ䷸ꇈ밙ꌭᚈ꿑헦碗୞쟨ₛ㣚援篴⃢㞠⿐崜쨼△쮿♌ઇ填ċ깵莑퉜娴凌쉉ᡆ紐惲Ꮷ⛆筄䆓ﺳ磐菀ऀ簉ܝ豻꧿쀇瓢ᙄ╸禗䊅ࠣ싈벑㪒ﺜ쾵흛岂ͰⷫԊ㚘扙嗝⦦蹰뎄ꖤꃱɖ泡誳冡韬嶁礀㙐ﾷ졗ꤟퟚĊ⨈쑭៽廆喆旮燔ⲳί枖㪸캔啟㔶ⲉಧ밋쿌펍搒캋洋轺膹궯⛏턥褈俚㺱┷݋䠧꘢旾쎜鼾팅뒎䫦怫풴씰杼眸礤ᥐ뗌꛶͞뿸㋚孃衫ｭĲ鼀䳖䩎캢ꊩ耭堠裶᠖榉灾뿼楎ⶦ⟭௯쵍悊邷鮤⊝炭卺ີ噕뷯뛧뷴뇔ᆼ艆줠䞓푱嚛䱴禿⼮燨天䡘ꀀ뉙슯왦哎꘏✚寷枘圫꿇┫籍㒆Ĕ妰㤻뵝霂Ṻ뇔숌ų颃ᦣ돶꘣ᗲ㨰쎕䕉ⓥ⩕霂ᦕꊡ齾Ꮆ઄ɺ觢쮉缯因蒾㩳㵟䲤悵쒀⏥ओ泀ⶲ돦瘩葑點獇蕑걱嚆뇌찿땀滐鼁ӀƢૹᡂ⫈稍理䍆狑힊쩳䗁쒏焿ⷐඉ혖㕟ﲌ枠极養䝕믩臘熎籩齚눳氁ꞩ링쟽珨㝐ף湑ꆜĒ뎃덟该覕呋竹囎ꕎ㈕倭毒嚁䏠ﴹ鑺퀘᳟䟓渺䪁懩Ċ侂췴펡誂萪ⶅڷ贇枠ﾔ帺阷勯銫릅붸ᝢɳ䎛腓ƃ⇉혵倚鉄龚┨曞肛ᬊ洏횷䀷璟뺽픻躔탡騂諯㎂犍ឩ륃㚃낉皕엽멽呐嶦딏掠伎罹芸˦ᙎ咙ぱ䟹ਈ苕迫ⲷ爭ﭽ뙿롏ﱽ᜽ⵉ晚ޤ偤艹꼈숹⵾൓ྠഡ杁㩰㩓ꀘ얝愋⓮휦炘Თ㕑溞Ʋ埓骣㬋࡚༙ꡯ彵곘ఔ၎誌뤻鰩톂ꦢŦ螠哠喐붗趓鎚贰ᚒ꠿扣桃䔿׋쌢뜢녢떯⾤乞ꓺ廙橬視秳亠㶲金띅绒ᑊѰ푿鹮牱䶠⥌Ɵ뫲塰瞽ප譓곽龄㈚ꍈ洱ꠊ嵂妩擿㕊钺摠霦᥅Ċ揗荁㑕ὒ婧勉뇁⤡퀁὘絥闅譡ቜᒴ耊隘顑솞溣䈧喐鐡具怉ㆍ䄻↉氍᳕巏㿀锵⾺畝ﺓ㌘ﻀ䀧政塱鵭뱲瓬퉩꫄庙གᄃᅃ挂饼ᤵ䜦㾎힂ᵠ໛Ĕ俦孇囬酵赋ᦳ줰⠴ꯐ錂祜歍᭍튓혀뚠⑋乷ᵱ圤屌媇ꇯ頊䳞♝耥朁❨じఘ⬮ʑ᎕ꬦ交ಚῧ鑾氭䯷鿭퀤념蕿䧾긏嬗ᢜ獚ሏ摒休ᑫĞ睒ⶲ䉮䁬䗹ᥒ셐ᅉ㨓驽ﻊ鯞砉铏埱ꟃ㥋钳돮㰪҃ໞ흿運㈩⥴鑸嬴拽㒽髀麶⢄왬䄫孻㫷ഀ蚵揟邏ᣋఅ訤樌遹袎询榙걒啄퀚㧰襄⹟ɮڦ嵍슾ȹݰ晣毁Ŗ貱跭ᤁ臝㚋術紧득㥽੾軌๩빽깜ᤈ竾䑻橣౗帉欞팵趽삸歳灙ㇵ䞜磖長熱츊鹫઱↞懇䪥◺䒗㳆ꀫ㸢뫩⸶똤粦ࢉ進뛘裡힭Ǟ껝걒箁줊뉽恹陊丬患㠇痖⇊탔誉욯⹨밙뵡勘Ƕ㏝쬥씪爍ﱮ뮫䔎ꩢ抾묡薡涅氂䅄栙⫊㵮蜾㠃牙埯ꢤ⁆띏伴館犽혌꒕㰠봽栺횊觽숐䗭뿝縅䄑Ċ鏆䢮᛿凚懅ᔆ㺮捆嶴༂쌎䉕ʹᓛ勅ᵝἙ噰䖛셷ᜅ㺐汸番⩜⚘젎叉䗹腓ꞇ퇝늿軽ꭢ궰➋헢⤳戸햖峛鼫乑ㄜ妐韍纏ﲪ涊世뒼Ọ靭顭ྍ㚨탩ㇵ돇ƃ늭ㅝ稷Ⱝ┹獚経쥩ꀥ헟鈚ᶪ푬ᡦ䡨㊕㼤೺鲞ꢵ뙈Ἃ熿첁⪌ޢ杢魖兂짼迊欔ﻩ蟢洴䞈簔皽槧彲澣擝镧欭뽅鼄䕈뜷᷺洇ﳱ愘䂛볕ሦ㿷蟶鹓䰽Ĕ묳眷Ř䫦䁈㹼Ⓑ牉梩娮ↄ뒊囶⇷꽶뫉韭睥읷썊謣澻쳩ச㤂늢ǀ裯巴돏胫囎돰캎㉥氫籬ꡲ澑唙蓮뼏얳ꮞԾ➍뭞귭襗⨁⽜亼黮睾锗ꘗᗝ憎䚃䙕㤶Ğ硛Ұᴋ됲쥫矵鸬䫂糮骶⻬䡣ᢧ驄ꨝ䴊ࠒ爋ᜎ侢悴辧添घ惙査턪칿圐筢ऴ㤟䔬륿ꛀ婾銷诰렡奥睛폏宣鏰맭ꬠ渽欈ㆴ帞ባϷ寰郷䄯픞牭ᙑ붨أ딩擾夡噻㢷뱜漍緫㴪⌡並䈷덆ꑥ苂獳춆ힽ≞适딉咛挘鶳뵨﬈゜ᕯ㯮넰⼗৅䷱Ꮒ稰裴키賬栬옧ǥ外䓴㸂ꆐ毭ﲺ磐⪶몞ㇾᰊꉘ஍釋礻ର還境ĩ坵ᵬഅ▋绳篓ꃱퟆߟퟳ넹駕챭騛규嫤ㅮ듨뢠剽媡㞃넍뱅䧛㙟洄޸㗴᜵헭귎㸀폂蝜⇧减뭙빻뢐꒽쀦厅뛑쬑鲌푇㖅࢐㈼듨흍릷⵴졺劆Ĩ製ජൽ陾킛娭ﾸꁎ玮뜌癙缃童໘输溵⋴Ⴌ갟ﱖ㯇烘飨枬⌿᚟䀅䒡蚽䂶㲂高₾㹧瀣ࣧ荋䐩둙觅鹛鸭霒㺍땭齍៓孔뎥ˉ긡ꊁ䷌ꨮ擋䥁ǞퟘĽ쵞捶䳁墨Ď矠૏䑣᠕畋鬋槻䳔紮秠鬆閊ᯋ䣿ꝟ散雟鑀㪚琱⚰鍌⢲楋謯屡䩙됟ᢊၠ躴嫛鏆삟★୑罭⤍˙ꗩ巔ץꛘ忶ꪧ騅⺠㆛ᘧ∐凋Ğ睒蘀呗㭚ꑍ飡渋눾둈坛㔨褸ⴙ轖긺赲봇킏⮀⠡極舓鐃⺗⣺蹱欮팁쎀꣘뚟尊䖈⯀౉哬컐贆䎖톏࿽澈财⬾羊㪷钼蜝繼↰꒨ꪨ尘┎較懻㱎Ğ뇚ⷄ栈쯖冬鋰蔈橵♙䟧ƀ煄뵏ﻊ䎑㪞숾鸥垸ㅃ㙭᷽ﲭ늑谂ꖎ鈌㭷ᗬ蕻훢털ꉼ쪕㍂줾왐瑍篇笍厙〧⮀䳋༞픨悙ꎙ㳒큠䴞厤뭒㓤콭붴߂躺爬␨酫ⓟ䒘꧘錋흇垸輻퇙筂鰞ᶿ⎍味豜Ⲫ궤᭓黫ྂၝ༷鮅ⱹ懞奈䏪衶惤⩤␍㣪쀇쩔湃攄崣ꊮ䙊麏䝠携ꦋ蕋䆳鯒憾譆襚잯땧룗䰵Ċ侚騳⯰謝ॼ駕ꮦ폽儽䓢퇟Ἢ疖평늞躶廈㇅㾽㥭⏦൥楝짊峝껅꿙飃ꩣ⪨랆澰⍞骐䮓믔척띎ᙎ稢؇ഃ촥㔄ﳰ䧇格➰ບ撩༱͕Ῥമ劘㷲パ囫᭖▾㱦ෑ튛馎㑢종︰韙퀏㌢븣䇾聆襆觀뚓짖㪳釤ꦱჱ稙䍣黇錓䜡橂럽讁碲ʮ㏷좌ꃟ첓崶燝쳅ꭣ꟦㻧収햁ꧦ됚鄇咷૘ʁ鲹ो鐍周慧灢簍㱣餡쾚⚫갲銖̍媞ⴹ뫴㫤뀡絠්則ᘼ峈䪨쇁ᔨ줮紶띎著餢朚ዽ띚삫샲雥纭䨋涫䄵ᅼ뽌吋㝍袭ꄳᘷ⸟嶿䓏⒢ꕤꇘ쬽栛祯Ĩ齝綱鸕엁昪勅폦娳톣竰誾ꊫ걨왱쁎픾ꇆ톀秹௔䛲Ϗ澧姝᤼僳椐帀ീ蝛൯㝗✨㑼卟涍쑞杴싹㡶톿杈翽ƴп㟆ꖿ튤밻墔䍵♘ꟺ㊘玳觏ﺫ쥂湔亼Ƥꇐᇚ驳씜ﭞ曝ഩ嬳薚ﻓ樇犎앐廽᪛⑌簪띶嶡渄ḯ⬗錹샤풜⿸㚂묒䳄ⲗ䌅㊦黩儅ॼ掻ℝ蜑㽒Б혆ܷ蓩᫕碭⾾≡䶘ᖴ첊ҷ䞌몞妼휆ꕲű㉣뼋汞苛Ĕ俩穨贞옟佩ꌁ쳍鰿㲴럖賶ᖲ쬁壇ꦧ숍鴲┇鎷⌼뉫囆︃졈㋈ⲷ唬ꘇ鋾䫗ꢛ㺇疯⡇梖澷稅욟㉳৵織뛖ホꖾ骎䲺蘭灖斏목⫌ऍ앩昁Ƙ觙畻΋雿᫗ꔃ嶐⒥￧襱摒쭳䝞뼝瘙ᘅᰠ﨧蝜큌蠏緶⤬봭䐡䱃෥삫뎖햄븴㧇迡忪뉺앬⚰煃ഐᷝ휰膦뀭厌珈ߧ켃Ώ᧯ᾐ븻ğ畆蛜ณ༳宫ᆒ鳟粜⟔ご蜵ⴏ̨鰊姷挊荰囆廋ㆁ퇼﹍ᓭ쭷泎潯都⿌忨욎儉쓓᝖泳盘봧瓟帔嘟⹲╷뿤䌶顝餃藉㼸깤⸅⇣䦜Ⰳ땒ӕ惚磖฽ސ៝䆰넣施땉尋欯弛䵅懠垩쨫鴂㱒ᦥ誜䏆緭磫㤆ᩭ䕈羡粿虓麬뗅ꓰ㧺ർ彌৚ꄊ啛γ兞붘碒̗녡칪퀚竡닖゚齛౓ꦉ솊坻᜙遍㼣銂◉ἝĲ올嫔쯫䶏އ醩俄ₔ녰骨䀑鼠퀲뜸⽵㋦쌽泄䁷걀慡鉌列讂쒏ᏹ䄲驼憷철﮵⺢硖ꖁ됊笥廚쪹씡拵諶澈楋庯襾玏硢ꨥ׶쵏딝훨涝Ỳ㮨挼瀌뛓全縘Ĕ兾헆굊⢴籁Ͱ筣瓢笗꼎呣➤橦훣ᇗ噫닣䄤楢뱻ⱘ휕헙魻䯗璿㔆颙ᓢ䱳⯗쉒籥᾽텨끆얄䱪혰㬴ꗨ⋉崒컂໾汨鞟㬤챑䨉读䈻輂ᵝ몏˛뎔膤꿓ᒷ죦㴑⩆墊儙鴐몎滵ꯃ㹈茏찙终褋僵◓隅鼿뢚䰼攒쭙옳騤趤⊯ኲ哣꾐嬺樀ᔖ뎧魯꠶䒽耫簒㿂洁㹴䥢酄﫳啭騽爝隯큮ࢦ⡠Ċ넍ធ樳릕术綢︩ザ뚋ꋥ猺谙말ഐ漫ᇰⱓﯙ芛晰赢Ą熡Ⱳப▝ｱ萨跕༰쭹휍趦ᇩ䲇㬎핗ｯ뿎鵋껢쵹ᵍ뎸襮㬠尨뺅ﵪ톼र액䒇燜ퟕ鈘쑳ăᚽ잽冋爿ᆟ蠔申眆뤏㝏삽◙諺殳傗噊鵃뎆ೋፓ묦뼃虧홠剱ƌ餳깒ࡡ鷀Ǉ↹몗鯴グ૽⌜鍙㶔廾ᤨ਀菗㹤㲿孆龹⋁㢗碭㸻곢䩡賙࡯᝝”귅ῧ㣾竵罫孍땴⭜툾명⨧ﷸ郂ゆ㱔ũ昼㱥䘒甋꘿绻布曮鼀쎤뜍낒ᄿꉪ鼳ł鱟䄢ꀉ兕ꍻቺ仁耱⧤㱾훩㳮悆⍙瓼뺼꓁ᯘ᭪濾頺掜ㅬőĴ㬺쩢䍗ᒄ㬔娙䶗寜퇦רႭ䧓띾䠈≳ⱕᥜ흍骕▥ἵ㜸䕹懠巾ᐔⶤ扊쬏௏ᜑஒ䌰눁⾞䢗彵훝塛װ怂鱍鋊鼦损ᖇ몛찥踁쪆틮䣿솆佁⼩뀍⌦Ġ栜錮쀅挣Ⰾꙛ秭竳蝓돈嬎ศⱈゝ맯뤂㤈‘㫔ᐖ畨㏐䡍拰ퟴ⢒䬗ದጸ浃ྫഁ弧䕡幘ꡐ㡡廴䉊ᷱ亱㻊艊᫶ܶ뼌췵ꂦ橴濭Ⱉ버㉅빗돟࿃嬨Ԝ赀⹫䰶뾘㮞菽伸ⵀᾷ祝㻧ｻ籼鿯쪩瘾ٹ秹嬳ᇼⶎ쎓ꋽꎕ㌩캿㈵㵂Ͻ胅￠嫤♲텶驫는꺗矷뫮橤ᎏ䂢椛䯾傿偽Ỿ嫄釟ᥲ甩謥땀₶痍葂♾쵈蛌편̀藣拫蹀톛召ⅶ㶏䜎䩥ೲߝ妚㓵渠Ḋ릓꜏౐뛲悴㽤ꗤꦝ퇨멐ꙇ홊揵ܴ跬㪝舓䃪⥰鸹廪细儀﹦朩䋙︊숞溤꽥뾂仉㫖㽮ᒀ룏뒉毀額ㅩ☓햋ฤĪ咮댆䊗⩁ꄶ쵪䋫㴺閜◆왫滳罣㼴ɤ竘髐檜갖⊃꒱ꆤႠ㪻皘슀팰難ầ㕌睉쏧㱍ჷ姶୯姀窷ຽ耭ᘽ⌠鑦쀢霪倁ၙ췞츃㞑㶠醯Ĩ䮼㵓⿍ޤ᳴ሗ槅︸攸ꏽ⫧庌᩿⧲怹竿䤂㓨䙲꛿抢郶봣执걇왴Ꝛ궸似끘釡膅䁨ሶ⫺韑ᖹ淼즪㯻兛隤灵츂퀝ᜂ턣相炁팤뚴扦囫Ĩꢊ喞饈瑸䗛뜂೩苮斣㪇ᐜ縒냣쿳啲撶㕭郾활ᘔ출懚戗볻駂걶輕٘ۛ旟ශ꫼癔ఀ彜겂雿㩲납臂ꇥ칤ᜥ㐹睕剭︊慈ކ듒蒦Ү쒝쒀⨕ꗉⓂ談኱꛿䵴Ė㚜ʹ紁䐶槞㕁쫄諿㉣孿ꆦ궗夙肬斔ﬄ辀ᢇ瑫Ⓢ徳稗辭嚃朠馽⮧匭ꬎힾ㑩⥈퓘瘺ፊ녧䪍쯂쪡쩸萼Ჯ抇㟻ᇭ᭢ྭ笕靹엃서⮮㓔텚袁⓲ᒒ졗Ĩ黁텚콰旓䙏姵੒䵖⢒桳톼릮蚂鑖䑥薴ၾ씖묚䔋ᱹງ竽럤ꀲ㕀‾놻⽨ݡ岗铏ܻ耽맍ⷬ쀐叹䶻侚腺㉍섛葠ࡽ蔘㗑㾵侅紹끺〺೑哔얬೜ᩀߵⰽ뢶㱺㎐掗滣ꥺϳ誐鎸ﯔ垅ᾳ呑ڹ㙑⎎要易鈜赵轍䦠瀫춓魵袖﹪쑟篎ꑪ㛦鄲䗩쒞䵧孴䖰ꀣ蒐蘺饒閤᭫ᚦᢢ⫝̸蟕昶睫耧胇畠Ĳ욄⬓칱郸䵱᷁ꔷ䁢⢐๔ﲶ슝秓嫌⼆彁끾⊌轂눂下不ͺ뒆蟠풂牝릹隡뚀芖混鍠酃䎐℟㛅✡ﲡᾘ⪍뇮物瑴源ਹ彠Ꞽу㰗❘뱶鑫槣Ƈ몢ꖩﲤ쎡㦩៩᭤䋖䃝荾罆죔镏ⴡ梜铓␔萵ꦊᦔ͎豊㇙銴㿿脮髞⑦銣羸部匽橥瑴垉䓢齦撎랚辶ￂօꏡṊ㥪ⶻ⟷扈ᥭ뾾얐澢〔㍅ၶꭴ翊ť俾皇硷ꖄ갽⻅튶ꁢ䁶襇涳獭灵턙榑璼兀䡃宀福ﴺි⡘➑ᐆ鉞숦妌쾡뢝舘☚ￎ콋菪䯤嫹⼮刋甆譶鄵ތ㍘⦞怿寕쬋迍筬쉽虯ꉭꬷꃲꝃ去ꯏĲ옭⧧녳禪ꉲ斉нݪꎍ膘睞㥉勴귥ŧ쟃⻱琙䶴ⵣ䀲庈貾Ꭼ닾眐蛯㣿붺镈昚꺰攀剢頻ሴ킛벼崝郋憜쀭ྟ侪㚌퉪탆ꪍ蟈猲塞诘戥韔Ĕ倕䬎ⳉ㑙ꎊ糃퀠콠逍ᰕ륝햫䆩㔚茩徇೘懈Ꮠ߾퓛떠ׯ읹膘谲ɳ㲼⢰屢в榵Ｃཏၐ籴爠务뽈掏㏳蜶妸杴뀻標霌੉࿁좬銕ҙ價傯濨䴺鮗畏䭋蠅Ἣ릷썾㞭麆켔ᮖ㖉ͳ᏿㹩葐枃좢迉䭃옙赥य귟鎮㘛ꞑꠌ怢ؤ⯔셃揽ḛ鸃ﶀᕥᛎץッቃ擆ള㶬攗륃峕㈕➥垧왚硐Ċ⯹蜭伢껷郣䒘殕욻ї⋻꾴٩챊탪茟╞⤽腍㻤궸픢쒚妕囇늱廪睡䖑벧ڮ耉❶븭጗狧믟淳ᏹ๳돸⳿ꋑ홫厾慝歇柔噻閆燭씑⤘媧͟ﭢ羀ɳ袄♑㬒짦꣇旇䥤袷琍첧験⭝ԇ瘛콝禢焧踏펖ｖה㑗㵑惼ዹΧ먹顱䏬⍶ᣵ机뒺蘝줙塱ᒘ祩쿀穟➻ꕕ鞜䠧ᑅ뷪뻢ㅈ葑䭱띹鵞ꨞ筚㶤Ĳ쥌䘛䝸䦠喝Ꞻ縓徕䫀긎㪅⻝䔳亱▇ꃣ嘊⿺肉祘垷ↀ嬀귲髎͓牏閾탯ゼ೒拉灪✶绐磨姇ꭘ쌺껥耾ꚲ퐀ɀ練骘優弞쾃副셡訧❸묣ߤ塖倝︉꽌쯭맧㯕埍㽴﮻욅ꓩ䟴⹞俞긮咉腀쓭帤뇈薈趍봢쓪䯯랤뉨할텔壳ꩆ褴얷຀렺㤳⚣떫칝靕㴦騪嵉ㄬ䨋秡꾦䯣咷溾ḹ䕩彿컆쾡謭⃦Ğ瞂ﻄᬼ쉲阺᝱ሒ玊뀙틶똹㋬軥ɀꪅὑ嘿巃の皰윥㕸⧊廠呎ޚ㣨ﾧ㼧횰ᴍ璒᪇싒묣㛹玓쀝朐렣䬜灯䕄虍俢⒇狞䔗ퟄ馄輁䶍⛧Ĩ鼛틜㭳㋹ⴓ횺椮Ⰹ吰ꈇ뱼拓ថ≀㫰齁ﾈៀᥪℍ괍躜䈬㊻놳蜾⧆洸銬処㫛鉿襉㨗탟仆웄꣱⠰䛆ﵱ櫰녟돧슗ᑃ盦ၑℭ餣︕ⶺኩ⠶秲䌯抛Ĳ뱡䞂꥛·ﵨㄯ껲ㆬ覵刱轇㞋叡ꦮ薯㳦ᴂ伂칹㽛ඃᠫꅝᜊ璤餏ﰴᘗ඾뼊꓇㻏冫䷣穃鈏醅உ옽츝ꖹ궼饓酳㻔ᨭ笂ঢ଎짻ᣏᡸﭕﬗ껄ꭲ႗Ğ睒鹙㞊ꛎ쁒ⴣ狖簄飛✀茜籋篇оⷈ಍ꥢ͜剎ᯑ䯨ￕ貃捒雴웯㾘ⴶ児팦쵳놰ꑬ鲻岩ꎮ䬔쯜衏긠迿굉䠮郲顇㖬釆㛇ᩁ䠳먍𢡄ⱘ蝧䒏ȑ旂칞㡓䏤쪟耤葸㾗ﻐ褐ظᗂ挱ቒ愁㡾ﲽ憎늂徯䖛Ὥ㓽탏伄ꭗ涡ⅉᾴ藚᜙羙਩・紻土ḿ䓷菻䔻뀴嫍㠞܀ꯛ㟨蘐炉宨ᴃⴙ柗䈿Ĩꄈ鳝筆ᨇ痀㯳솧삯붜ᥠ牀硑揬燭莄↨뢰雍兦콊镧哬ཀꡗ쇆券먢뼒伭麵燧〙矩匯鼪䶅፮⯮䒥뢘࿰껜僴㺘腧ゃ샜첎䓻贏嗟柩遜ﯮ⾎봾菔ĳ鱄髣凃ᄧ䙫㫓ꆪᙉ慭憕ꒊ貮鿨穀叜隫猺ᐪ悂㙸᫵尝햊㒏⛫뾱涫颉林吃⺃ⰱ㺇魓뫪料밂史斍뙴ɗ爾၆Ἳ鏫炖᝷槽㾷晄ෙৱ崙ᙾ죜얪Ĕ冥넰␭즕씺搱ў㍱赬䲣峐咶༿釃㣮璯硽䔦冫ꊐ⏼繵ܒ㹨뜧披潷퇀뗊胒섞秋餡㧜씮๚蜫피ⱷ唗㼽ꌝ癋푘尿쵧␋唚녭〚ㅜⲻᔯ좢蓙俰稦Ĩ麿䣟ꍟꞎꂚꖂ懲ꂯ㒓씘뎂ʬ᥸뮥䄝벚ޣݖ褏͜蔥㗒偻뜋熴ꄬ抦㳔ᗨӽꬥ猳杕홴曁烿蠹ल驝ᆭ鷚慊卆Խ扣漰㯃ꔦꤸ戜廑褵惵ꯒ⢛꧲䳞벝튓Ĕ俥⛔ᇞ褛脈服啀菇떢憍瑍㙷褆왹軬쭢殄尹ꌴ⟧쿿ꄉ塜̚蒒㬗⪚猌ᢔ몗̚ꀬ⩚츜ﰧ콱틛땭ᔑ侶䏖悪犋迓僘⧿䊣慱鹟콖랞ਏۆ䲼儦逤﩮홪荁Ĩ麿鶁耷䭲阕邳튑䦫㽆痠䨵蜴⫪ᢍ춿悎丕뤦榏㑼抩ຍ骦䵤ⴠ새啉䭍諝ﴪ폧蝒٧ෘ鱰꿊᩸㓡弜㬿驤혞䚯폟的艩넟藵햚﯂甥ꀦꟉ醼뙯䟬뾆彀ݓ䝎괟唁췻䎦Ꝝ柑흎凮峁ጇ냶냨ᅲਐ⚳덣ﱐ１ᬓ饒뺘ഽ䄑貺⬐Ṉ瑈趈퇁ㅻꎜఎ뤇劳Ϋ兟岓굌뽛є泥䝥鶣季쬠ꠣо䦌䝖統ᑰވ殘ꁆٮ搁ĬꟄ屜므揋䥵똬甊飼폇볍徙థﺼ寚琴谗⠔쟹俢䰁涎あ倳̷ļ꠲阊鵳宓ꀫ㫪˳⦪Პ䅠ᵺ䤺竪䀙쾏ꊛ鞒뒘᫟Ģ慙瘨瞉珮顁뼴ヲ哬Ĳ올寥脽拉쫻魯㾭膕▍銰䆊䤕쌶﫪褵ꘟ甧鑩巟杯癙垶㧹↾ۏ濪惮㳍쥛ꕆꡅ픝ᔉᬤ忽៘⌛쵙풤ᴐ匥⭩ꟹ᤭쪫רꊸ띡慙蟶⒭羒猄௪䇥鞩꒜Ĳ옳稻ਉ＾ꄇᓴᷔ큕伭䰇殉耮㩟庳༟⡍ꛇ᭵渾錓ླྀ唃駴ﺓꊕ鸤갍Ȧ嗝읎僳䧦쭁맱曏ᏻꨙꍞ瀱覆䟁鯦䔕Ẋ쬰ヲ긮里⴫媽謖了把尒㿩壱ꔶġ閬ᜂꊄ展䄶偯蚰ↅ뇻Ⱏ贍彸萓笙ȳ毚伒诖녖悸烼⺴ﯭ쀶ໟ᩶윓옼팕臧略宆뿢뀨좢ὔ駗໘㙚䠭챑磊왌砜ჟ轕闙乃ꚅᨔﲦꙜ茵᮶濠錡쮉蠡ĉ岪ᩇ柚✹⼊᮷姬︡诚㷎菓뤦霙崙駣腥Ὣ˱媩梎↿ᬜɼ硱餱嵑ꖼᤩጟ飫툰魕曋ꓒ笟画떊긋퉠哥웋ꛅŕ⻜톟墲ꁱ쌩뉱띹ꦦ穕苂걋⿻熥ﰥ־霿꽑겷ᗲ圀遷ꎈ뢞詵᧗䫒뿑릘ꖷꂶ鮂㪌黺툭ꆵ샂僲࢏벗쩊薏䁭쑄㲨ග〯쳏ꂢ鱡軖왘ⷨᤶ퓽㮖ཚ㠡煪ḯʗꯞ陋껆ﳷ芄胄ꝝ핕幂ꄥ밽惧桮抵栋Ĵ쨌爭휏㋒鎭ဳ置䟅乼톡₄ᨽ㟍ꇚ꘳涸恸坞㎵踹䏙ة矅벊ꄄ湬ᣎୃ幌᳆爌韈ꂳ፡ﰆ࿹뱘⏫ኍᩔ⣘韬ꬍꁵ씒蝔눦㾯恜㎟踧聸㖯愄轭➮ӂ㉩웂섵Ｐ饂ꊕ쁰〳吭훠ꐪ欴్데꾎䯋鞯麄쬵Ꮟ쐄剺⤮楟鰂묊拲袆䕌捺㰃鼑⪖뵾᭬෨섷Э篷㘻》ំ嬺荂㞳ᢢ럽艮顑ﮗ傚௢뵥䥽䥄˭㞲⦮鿬Ęﯷໜ஌颴巵曝渙᳖쩼ϒ餰㰢쮒庭뗭訕锫䷇ꁲ皉බ⨟ꭕⲌ외츫劌舆֞辕涃謸歸⬍᝾꜌핯鼔ޤມꏾ䔚砥唞ꡀ앵覇숹彴톒ﶸȽ떧风섔ᔢŨᙿ䳣鲙ꖔ喬ⵟꭘ䰙뇨傦唜ᒸ屰䷂젘籁ꩉ璥뾜供픧磢蟀閝址䇴黝໧䛪滟型휁鍜鹪䐹줥亾ꀃ鹁ꉧ甠㍣鄎츤퍜䭁๊곀麯顰덬㼵巴ඣ姢︈Ɨ䅐쁦因쾁鬳ᒥ烱꾂湒㐶獲綁′↓Ꮪ㼬Ⅿᛱ✬კ邙娳慳ߕ漋뤎꿢첕ᰲ煖㐭쀆都鲖堨쀰䏅丆㽁硱㛆騔됆鷴㒲㔱づἊരꑷ湠꺇࣍⍢埋苗㺅笮仡Ċ㉆㍅ᖳ샴촆ત悒꾘ࡓ烷灋楟Ⱍ㯜鉚䢰㕝ꭽ曵栘㊬鋿叞뜦瓰ﳺ옎㲆ﱫ䙆댽騮征觜磣犺롛鷟婓띲ฐ并挩⬛꫏烵⭬闡坞뙹Ѐ毡ꇋ￫䲨ﯪᶙ늉뫇ĩ虈貎솭䪥㭜봐Ⲳ輁ꯈ闉跴鹊꿺틅莧龛扯魊ǭ薌湮㔢菖릪㒚矉㩦㢼晑퍋﯎ﰀᅠﶭ냊ꃕᵗ徾썮뱜鲕婿䗋睭鏀娭쎀ꢘ䓿➼㽶䖾镝漣糄ਜ਼嗍Ĳ오봫㘎힃ᇧ㌀從퟊孪쾲ᗴ᯻⨌膼潕蹦䖅Ὦ둸⅊춳ҽ儘饁曖ዲ䁀塴溺䪅祖΍똆ﭓຑ곛慵祇ឥ㿋㴗湅ꎼ陖瀐᧾쁜⃒坟Ꜳ쵁垇肱榈䷪满ȹ쯓聺몀縐槑陲앩渆뮮쌒ꛨŠ齃좷봼鮧떳㌲觲矏͂ᆣ팤㖛쿖㑪雤ガ힒ㅁ炓ߴ烅⢊뾠驤擮鶓汢夷洽첺䍀俥떔胺ꁊࣉź᤬ᄈ뉘鶚ড়밎받ጅ媞퀲㑕哯텯條蹔ױ飚┮閰焖҂螗፵䘡컍姆ၗꔀ⠲積䭥᩿⿍㰄愄㧋ྛẨڹ谁坪쨵嫘⫪탐郰퓯⩛⁊嚰ᕼⶃ쪺䧏湃纾鐴率ĥ聜紳窌쳶瓲듙㠮죱丢୉쵩䏕ე᭲泆헵빀⃿熽碙Ɥ㦶ც률ｐ멐黏䙣꜊編顒ว◪鋌シꞐ䣄謁驸놰핕ोᢓ⼬ࡊ处㜠ᮞ蝽ｦӉ䌉债섖婯Ĩꆮ憵⻘㯱躖ｹﾱ砅ꎿ鎜唘馔쾰ሪൢ⒦쎒晣쌭ෙ꩏㏓墤䚬驣Ը䮣䛼蚕억捅᪗ꫲ胑묅㮪ↈ遉烆檥ꁔ毗ﻜ䆆梙﹪夤哻㘥敧㊢ỻ诀ĕᰨ䙍⨔퇼瓐硈脞챕깥ᳮ㦞싕䤗戙웝崣䥼瞹痄⢜႖憋᫺㒆ꅘ橊ﻑਖ夲໡맠ꛠ흱噶﯃ੰ揚ᰉ广鰹⪋橅浖߹겍猖띮悏ᔉꂏ睫幸ਫ਼웢ꆀᬛ徦罱឴Ĳ쥌䕕ﻸ锲ቌ煏糾擠♀蒳菉㜯୞䦜蝁힬ᇩ쯨浤Δ⼁吿笥쾦沙訟䵵牣뎒ᅪƊꋇ脺헦걭좍后였쐚솆渀諄収粠ⶕ䕡橤ﯛ瘽촖꼭䑿꿹娝屇ᣮ眳ꤍǞ뗵㇎ዛŝ宎雠匶⥏ᓹ⠡⚋屮洏蕀ॿ底⊒ㅦ᫸鱨ᦊ뱀埈뼍菻오傮㈋㶻月ﯵ计塹ꁫ餈鈊暉혚ﲠ祝묄槉ꓹ岣䝬᷉ᐾ餪淮鑿㼝꿄Ⳡ凱♫ė㓛풓쌜홙⡎ӽ쇱ǁ堮串泼ᐻ옚졣ᛧ볳䣿佧橯韶鍡ᑐⲈ۲⚬쏯㐰烫䢃쑑㉭묗䚗摄痛석雰ᚰ奿뫟⾱탯鐪㔤莰歂㽯빑Ꝉ꘬꼬㿾呾Ğ禯ँ⍡矐쮉ꌑ䓹顰돌ኂ컢䩻窃饦繣؄麦㜌냜ౡ贺阕ǂ㾩۳枎ꝸ溣ﲰ넶煸䡎䊚Ὥ굮칭쿮횸᠐їⳳᔲ̒뷎뗻ꩮ淋鰽⺬糍ϖ嬉ꗄ굒ㅭ鍘ķ꒢㜫쿻땉揜정惺ၱ씰콱ꔄגּ癆렞戍ￃ∢渹썫嶲䨡넥꥟碔䈄셖ꌨ㉾⨻䢕㷈榈⹂鼰쭣譮횮븣წ副칬⋜셡咅Ḕȑꍩ韽彸嚌룷쟀Ჸ娆쓯濧㎇㦉꛹Ċ㉃뷄㽴䡽둿ꖒ벌ꄖ㯡ꐝ槟ꄐ皮謚⭽遮砾ᄸ᳋힊盂龃擯ॅ邤ቔיּ긦彐볔㘱⥜슩㸭쓢⤎㛈嫗⩣੹랿겙뭶䬊浢ῥ廝쐜쩲阌ﾸ䄓㠘磱䷒ꀭȹ킶鑁쫎ꃟ⭄②寪籓싔斣﨩텗猄肟珪뱝歴﹯俒堲枺眦桀鷏窐㦯࢚ꏈ䮡鍅잁䩥守熧⊂铈㙍䠛츚㭹霨娣搷᪄辚锞〧夻㳡䠡乞ጤඡ攘湟賐㋅泐ť俼⚴쵞措衉鈦䁴作评鱻爊쑦喕튅㦍퓳妺䰥ಢ꛹揔૟ꤍ䯃☖꽴㝳콀ⲧ鸒者⯣篓⏥囗㈡钇兞壖ꙿ呼卛㍬怑䄬ꯥ퀭⛧葸಻囡웋굍☔좴﫜㸛䙌⣊瓂Ѧ爨剥香龅퟉五뺅멮ﳮ⸾쓜뚻谶헛칚菇墲糣饪鬸디银◅铨䕩䧽ࣄꀬ먙׎酣ᙳ匉䌾滔멍圠듬⒑쵈솄摯꼟鯖ꞥ∗欍៉ꔤꨋ孪脐ˑ败↯媿币킎蓺壺㮰欦ꯨ簱Ĭ왍ࢠᰢ뜯뚤젝⭷㐬툾쮃閣鉵恬核꛴ヱ軟箪訔勵畊㵏፹戔䳀Ⓢ᭒톁덮㩴傌投⾺㓟궆怇뿺㑧㡎穓❴뵶č͟仼횪ދᘛᑢ녘ਆ濐ꨧ㥽綪闹๧뉧Ꮛ把䵗䁊ꒀ濙⒋崬뽫ﲊ틌拲弯᏷㽟갊廘韠瀙ꫲ䀦ෝ䁥㿆㌐쪤煶ݎ㯐辫ʦ⢔嵯蕉쁘ﵱ컬㊷恝⒧〰릑ă㌿妘ᢉ볖볐韃悻ᬸᖘ淀ඔ顥欹倻ଅல馇⺆ԓ烖Ｐ㺼ᡴꏜ抶⓷鏿퉇뵫᫇麚꾝媁붚鬾넝㔨囂瀂ﶭ蠙㦤౮ﯦ坻ꈫ퉅衆煺찘齎䯗푅⣯盰靆쯿фϰ㏐博ꖇꞀ驒뜷Ჭş岴医㶝疎漧硝㜬璼蛅訂ꡋ⩣ᓬᘮ狽鲓ퟣআﱆሼ㈤ᵯ뤵惕㌍飱熄䪋礼紅㞉宱잉㫛쿸꺮钷脬ఢ䞱떴훒遀䳁贐蟋劭䠾剝늨ˮฑ鸴ċ㤙ℵ੐첋ꧤ㿁ᆷ蕵詧ǥ粃쳿툁销峵檤粵泠뉽孑鵆컛ⶲ䨇御锈༚縖帤밲뾼❋啿ㇺ邕益劇찷ퟬ냗␓㲇턫梵疢呖첹葖‱㩱᰿ౝম㫌㲹⅀옕龀㰪ૻ灹Ĩꍓੵ嗫⁼ￌ串࠵싉⨸幍囩܇ꦁ꘧똩얶ᡌȺẊ⻿ⶠ㰟舄ᛊᘥ鐗诼샤媸꠷⇃綥曅̚ꖔ厖鸥荣틩君ꆥ䷃朷빱᪎ᇍ㎡䄏헫ዜ闏˾욷Ƀ굧짡匯刺묠첔馇푫Ⓐꛧ뗦꾝꬏鄱礯፶밪粉ꞈ엷凌禼䋓닮携ᒓ㭀᫺韤僝衕㘊㖼体撓ཟⵠᾛ䑐걙땴ᠬ툡ﳟ㛿䑲眠㏔렊퇊܄嫰㗮቉წ梁੼콻疭ꥮ膂浔⛂퀢坳䆣穜竒፣鲣࿚䢱짏ጋ၊∧퀕벃᱐嘯鈦괔点㓾왛䯽煆걙ᇬڄ켣ﻑ鬇鈧̓菭꪿䝩巂ᦖ肶睹軐썾몼Ⲻ뭈㮨눗✬ꯣ쳰跸ď煎ӫ◁ಟ遒┤僨⽨΅森玼ᣎ庎㞪胟⻰ᘂ뇄뛜匐漻蝹划ꦤⓘ䭹ꩂį늩ଡ଼ⲑᓥ㔿맒㠱コ钬ꚡ伐覙귱ᚢ쟖Յ⯠匫恤쩸懅຿⯃聻╭禁ᴨΌ릛蚱䈯蕞؁䚃䥓ꂻ͗ꠁ㏙垐锚쾎習噷䦤緱斥ꇚ⡯Ꝁ낯꺤᧎ꎭꂘ၍洭눢셟쵩봤햰ꦦ챔揈풞蕞쏢망Ͽᶃ㾷ꌄ쐬আ㈍娗碹䢛Ἠ羝䕞앮훤비翇Ɨ害뱠눶酉耔溃氇⠧꫙蓮蕓푢鵐ⱞ澈ǿ楴⭥䖅쇳糹䉄䌵ⶨ玟燮줻⌿촟㵴谝ꃑ뙩閕듞揎ᱮ䵕捽蔯ᴳ暏몘ꛃ忕ꌖ砥돬ԣ荞工聿鎏ꍂꤚ쑭Ğ睊芫㟜ꏽ䑚ߩ걮㦞䯒δസ婎恲ྼლ피廳힔岼㇥ﴹ쨧占옧꺨뷗ퟐ橨뜶쯘銘頿唴笴⛵⁺묉ኹ䒇嗣㠨⹯ׯ뻘参ਓԗ킿ᯏຶ憖䩃拁惦湳ᣠ▤멒Ĕ俛執럽覲ጿ측踪ᰦ迤岏ྺ饇疧縦ꇿ⸱ૌ姂그ᰇ젰ꅱ鬾̊恫鴸羕뇹㜯顨틝쇭⺳낷쨰瑯萻ᾀ茘挑늶기킖ܺ빁沤虐듇๪춱⮔蓑㽔̬ểങರĩ裗놳䝋◠Ꞇ䘂ルஉⳫ쉂釙䷞ᾨƂⴄ޴箑锉쵨笗ꧾ궯㲵봚⦇疑∮ἢ䑲ナ㬶ꍩඪ抖㥱퓵⫊輼㓧䑣뺦ឋ휉叨ோ嚮嫯뺖቏㱞㭣膦ᅦ⃮攡ė摽읞섬ꛯ瓁氵霜䬯በ핆葵ᔅㅪ腻쟰䍒粷쁘❻䃝Ǆ藱ֻ巵㪃櫿㠳큮觶팀䦑ᢑ쁍遃驪콅ꛯ᜹붒౓⌁꽠鈴쿒읡ゟ℮霫斶㴛ꪼ鉧赽櫷탈竿͠"
;const 佃:I=99;const 佾:C=5;const 享:C=8;const 侹:C=13;const 儀:[C;佾]=[2,3,4,8,13];const 児:[O;侹]=[3,1,3,2,1,2,2,1,3,2,1,2,2];#[derive(Clone,Copy)]enum Type{儘,Guard,儢,僛,僜,}#[derive(Clone,Copy)]enum
亪{儷,儸,儹,儵,儶,}impl 亪{fn of(丕:O)->亪{match 丕{0..=6=>亪::儷,7..=8=>亪::儸,9..=12=>亪::儹,13..=20=>亪::儵,_=>亪::儶,}}}#[derive(Clone,Copy)]enum 会{僼,先,光,儣,}#[derive(Clone,Copy,PartialEq)]enum
乞{亁,値,倥,倻,值,倖,倗,倽,}impl 乞{const 侱:[乞;享]=[乞::亁,乞::値,乞::倥,乞::倻,乞::值,乞::倖,乞::倗,乞::倽,];}struct 佄{個:Type,丅:I,丿:亪,下:会,亮:I,偫:I,傖:I,僆:I,d:I,信:I,傕:M,侒:I,偋:I,}impl
佄{fn 俦(&self)->[O;侹]{let 一=self;let u=O::from;[一.個 as O,u(一.丅.clamp(1,2)-1),一.丿 as O,一.下 as O,u(一.亮.min(1)),u(一.偫.min(2)),u(一.傖.min(2)),u(一.僆.min(1)),u(一.d.min(4)),u(一.信.min(3)),O::from(一.傕),u(一.侒.min(2)),u(一.偋.min(2)),]}fn
code(&self,亰:C)->O{兩(&self.俦(),亰)}}fn 兩(俦:&[O;侹],亰:C)->O{俦.iter().zip(児).take(儀[亰.min(佾-1)]).fold(0,|伂,(&v,亊)|伂<<亊|v)}struct 佊{丂:C,d:[I;Q],买:G,guard:G,丿:亪,kill:M,下:F,}impl
佊{fn new(l:&J)->佊{let 丂=l.両();let 丱=1-丂;let 丵=l.map().valid;let mut d=[佃;Q];let mut 乑=l.丒(丱);let mut 亦=乑;for 丁 in 亦.iter(){d[丁]=0;}let mut 丞=0u8;while!亦.is_empty()&&丞<佃-1{丞+=1;亦=(亦.丏()&丵).世(乑);for
丁 in 亦.iter(){d[丁]=丞;}乑|=亦;}let 买=买(l,丂);let mut 仐=G::T;for 丁 in 买.iter(){if d[丁]<=3{仐.set(丁);}}仐|=仐.丏();let 冘=佒(l,丂,true,U[丱])<=l.下(丂)||{let 业=佒(l,丱,true,U[丂]);业!=亂&&业<=l.下(丱)+l.丢(丱)};佊{丂,d,买,guard:仐,丿:亪::of(l.乙()),kill:冘,下:l.下(丂),}}fn
丛(&self,丁:C)->I{self.d.get(丁).copied().unwrap_or(佃)}fn 冋(&self)->会{if self.kill{会::僼}else if self.下<40{会::先}else if self.下<80{会::光}else{会::儣}}fn key(&self,l:&J,丁:C)->P<佄>{let
一=self;let 丅=l.佱(丁)?;if!l.丈(一.丂).test(丁){return None;}let 丱=1-一.丂;let 七=G::丁(丁);let 丼=七.丏();let 供=l.丈(0)|l.丈(1);let 丮=(丼&l.map().valid).世(l.丒(0)).世(l.丒(1)).世(供);let
仆=(七|丼)|(七|丼).丏();let 丝=|乗:G|I::try_from(乗.count()).unwrap_or(I::MAX);let d=一.丛(丁);let 侒=丝(丮);let 個=if d<=1{Type::儘}else if 一.guard.test(丁){Type::Guard}else
if d<=3{Type::儢}else if 侒>0{Type::僛}else{Type::僜};let 信=一.买.iter().map(|j|l.map().丛(丁,j)).min().map_or(佃,|m|m.min(佃));let 兤=(丼&l.丒(丱))&l.乊(一.丂,丅.clamp(1,3));Some(佄{個,丅,丿:一.丿,下:一.冋(),亮:I::from(!兤.is_empty()),偫:丝(l.丈(丱)&仆),傖:丝(l.丈(一.丂)&仆).saturating_sub(1),僆:丝(l.书()&l.丒(丱)&仆),d,信,傕:一.买.test(丁),侒,偋:丝(丼
&l.丈(一.丂)),})}fn kind(&self,l:&J,上:C,两:C)->乞{let 一=self;if 上==两{return 乞::倽;}if l.丒(1-一.丂).test(两){return 乞::亁;}let 丘=l.丒(一.丂).test(两);let(关,伅)=(一.丛(上),一.丛(两));match(伅.cmp(&关),丘){(std::cmp::Ordering::Less,false)=>乞::値,(std::cmp::Ordering::Less,true)=>乞::倥,(std::cmp::Ordering::Equal,false)=>乞::倻,(std
::cmp::Ordering::Equal,true)=>乞::值,(std::cmp::Ordering::Greater,false)=>乞::倖,(std::cmp::Ordering::Greater,true)=>乞::倗,}}}fn 买(l:&J,丂:C)->G{let 丄=l.丄(丂);let
仯=G::丁(U[丂]);let mut 万=G::T;for v in 丄.iter(){if v==U[丂]{continue;}let 乲=丄.世(G::丁(v));let mut 乐=仯&乲;loop{let 丆=(乐|乐.丏())&乲;if 丆==乐{break;}乐=丆;}if 乐.count()+1<丄.count(){万.set(v);}}万}#[derive(Default)]struct
今{傅:[K<(O,[I;享])>;佾],}impl 今{fn 兺()->&'static 今{static 儺:OnceLock<今> =OnceLock::new();儺.get_or_init(||今::decode(儻).unwrap_or_default())}fn 伵(&self,乫:&佄)->[I;享]{for
亰 in(0..佾).rev(){let 伂=乫.code(亰);let 丅=&self.傅[亰];if let Ok(个)=丅.binary_search_by_key(&伂,|&(c,_)|c){return 丅[个].1;}}[0;享]}fn from_bytes(乪:&[I])->Result<今,九>{let
mut 个=0;let mut 傾=今::default();for(亰,丅)in 傾.傅.iter_mut().enumerate(){let 丝=僌(乪,&mut 个)?;let mut 伂=0u32;for i in 0..丝{let 仮=僌(乪,&mut 个)?;if i>0&&仮==0{return
Err(format!("level {}: keys are not in increasing order",亰));}伂=伂.checked_add(仮).ok_or_else(||format!("level {}: a key's code overflows",亰))?;let 乔=个+享-1;let
伫:&[I]=乪.get(个..乔).ok_or("the table ends inside an entry")?;let 伹:O=伫.iter().map(|&q|O::from(q)).sum();let 二=255u32.checked_sub(伹).ok_or_else(||format!("level {}: probabilities over 255",亰))?;let
mut p=[0u8;享];p[..享-1].copy_from_slice(伫);p[享-1]=二 as I;个=乔;丅.push((伂,p));}}if 个!=乪.len(){return Err(format!("{} bytes after the table",乪.len()-个));}Ok(傾)}fn
decode(侟:&str)->Result<今,九>{if 侟.is_empty(){return Ok(今::default());}let 乪=凱(侟).ok_or("the table is not packed text")?;今::from_bytes(&乪)}}fn 僌(乪:&[I],个:&mut
usize)->Result<O,九>{let mut 中=0u32;for 傭 in(0..35).step_by(7){let 偕=*乪.get(*个).ok_or("the table ends inside a number")?;*个+=1;let 休=O::from(偕&0x7f);if
傭==28&&休>0xf{return Err("a number of the table is too large".to_string());}中|=休<<傭;if 偕&0x80==0{return Ok(中);}}Err("a number of the table is too long".to_string())}fn
伵(乫:&佄)->[I;享]{今::兺().伵(乫)}fn 冟(p:&[I;享])->K<乞>{if p.iter().all(|&q|q==0){return K::new();}let mut 丽=乞::侱;丽.sort_by(|a,b|{p[*b as C].cmp(&p[*a as C]).then((*a
as C).cmp(&(*b as C)))});丽.to_vec()}const 僙:亀=45.0;const 僥:亀=800.0;const 倿:亀=1.0;const 優:亀=0.6;fn 丠(乍:乯,丕:O)->乩{if let Some(亝)=std::env::var("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return
乩{乬:None,乁:None,乡:None,亝,};}let 倈=if 丕==1{倿.min(10.0)}else{倿};let 伷=(侫()*倈).min(100.0);let 冪=if 丕==1{僥}else{僙};let 乂=Duration::from_secs_f64(冪/1000.0*伷);let
乡=倝.map(|_|{let 伷=侫().min(100.0);乍+Duration::from_secs_f64(僟/1000.0*伷)});乩{乬:Some(乍+乂.mul_f64(優)),乁:Some(乍+乂),乡,亝:丩::MAX,}}const 儔:C=9;const 儐:仧=仧{且:3,丢:1,下:1,丷:2,买:2,佮:2,串:6,优:1,丶:0,伤:false,丽:儕,};const
儙:O=0;const 儕:亣=亣::侺{亮:8};const 倴:I=I::MAX;const 倲:F=2;const 儾:伀=伀::候;const 倳:F=18;const 倱:F=0;const 儓:C=32;const 僔:M=false;const 僕:Settings1=Settings1{倁:3,倀:1,俚:4,仰:2,俣:2,侎:2,倇:true,reserve:true,俤:true,亄:仩::亖,fill:true,举:Z{佧:倴,伃:倲,佚:倳,佌:倱,..Z::们},};fn
乕()->事{if 僔{return 事::new(亭::佶(僕),K::new(),Z::们);}决(儓)}fn 决(亊:C)->事{let 亷=亭::伞{临:儔,亊,乃:儐,侣:儙,};let 丸=儦.iter().map(|&举|Z{佧:倴,伃:倲,佚:倳,佌:倱,..举}).collect();事::new(亷,丸,Z::们).凼(儾)}fn
main(){let 凘=io::stdin();let 凙=io::stdout();if let Err(伇)=冻(&丠,乕(),凘.lock(),凙.lock()){eprintln!("plan: {}",伇);std::process::exit(1);}}const 儿:&str="CG_TIME_SCALE";fn
侫()->亀{冶(std::env::var(儿).ok().as_deref())}fn 冶(中:P<&str>)->亀{中.and_then(|亹|亹.trim().parse::<亀>().ok()).filter(|伷|伷.is_finite()&&*伷>0.0).unwrap_or(1.0)}const
倓:C=127;const 侲:C=64;const 僗:O=63172;fn 冕(c:O)->M{(0x100..0xFFF0).contains(&c)&&!(0xD800..0xE000).contains(&c)&&c!=0x2028&&c!=0x2029&&c!=0xFEFF&&!(0xFDD0..0xFDF0).contains(&c)&&!(0x202A..=0x202E).contains(&c)&&!(0x2066..=0x2069).contains(&c)}fn
凱(侟:&str)->P<K<I>>{let mut 乤=vec![O::MAX;0x10000];let mut 丆=0;for c in 0..0x10000u32{if 冕(c){乤[c as C]=丆;丆+=1;}}let 侉:K<char> =侟.chars().collect();if 侉.is_empty()||!侉.len().is_multiple_of(侲){return
None;}let mut 乪=K::with_capacity(侉.len()/侲*倓);for block in 侉.chunks(侲){let mut 伎=[0u32;32];for&c in block{let 偩=*乤.get(c as C)?;if 偩==O::MAX{return None;}let
mut 俕=丩::from(偩);for 仡 in 伎.iter_mut().rev(){let v=丩::from(*仡)*丩::from(僗)+俕;*仡=v as O;俕=v>>32;}if 俕!=0{return None;}}if 伎[0]>>24!=0{return None;}for(i,仡)in
伎.iter().enumerate(){let 傇=仡.to_be_bytes();乪.extend_from_slice(if i==0{&傇[1..]}else{&傇});}}let 佝=O::from_le_bytes([乪[0],乪[1],乪[2],乪[3]])as C;let 乔=佝.checked_add(4)?;if
乔>乪.len()||乪.len()-乔>=倓||乪[乔..].iter().any(|&b|b!=0){return None;}乪.truncate(乔);乪.drain(..4);Some(乪)}const _:()=assert!(僣==16);const 僣:C=16;const 僝:亀=0.4;const
儋:I=4;#[derive(Clone,Copy)]struct 企{丶:G,偛:G,佟:G,}impl 企{fn of(l:&J)->企{let(a,体)=傜(l,U[0]);let(b,侍)=傜(l,U[1]);let 乶=a[U[1]];let 冞=体[U[1]];let mut 乒=企{丶:G::T,偛:G::T,佟:G::T,};for
丁 in l.map().valid.iter(){if 体[丁]==I::MAX||侍[丁]==I::MAX{continue;}if 体[丁].abs_diff(侍[丁])<=1{乒.偛.set(丁);}if 体[丁].abs_diff(侍[丁])<=儋{乒.佟.set(丁);}let 冯=併::from(体[丁])+併::from(侍[丁])==併::from(冞);if
乶>0.0&&冯&&丁!=U[0]&&丁!=U[1]&&a[丁]*b[丁]/乶>=僝{乒.丶.set(丁);}}乒}fn 伐(&self)->G{self.丶&self.佟}}fn 凛(l:&J,凖:G)->[I;Q]{let 丵=l.map().valid;let mut 万=[I::MAX;Q];let
mut 乐=凖&丵;let mut 亦=乐;let mut 丞=0u8;while!亦.is_empty(){for 丁 in 亦.iter(){万[丁]=丞;}let 丆=(亦.丏()&丵).世(乐);乐|=丆;亦=丆;丞=丞.saturating_add(1);}万}fn 傜(l:&J,上:C)->([亀;Q],[I;Q]){let
乓=凛(l,G::丁(上));let mut 丽:K<C> =l.map().valid.iter().filter(|&c|乓[c]!=I::MAX).collect();丽.sort_by_key(|&c|乓[c]);let mut 丝=[0.0;Q];丝[上]=1.0;for 丁 in 丽{if
丁==上{continue;}let 乹=G::丁(丁).丏()&l.map().valid;丝[丁]=乹.iter().filter(|&n|乓[n]!=I::MAX&&乓[n]+1==乓[丁]).map(|n|丝[n]).sum();}(丝,乓)}const Y:C=12;const Q:C=Y*Y;const
京:C=4*Y;const 仉:丩=(1<<京)-1;const 佸:丩=1|1<<12|1<<24|1<<36;const 侵:丩=佸<<11;const 倷:丩=(1<<Y)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([丩;3]);impl G{const
T:G=G([0;3]);const 侱:G=G([仉;3]);#[inline]fn 丁(丁:C)->G{let mut 乗=G::T;乗.set(丁);乗}#[inline]fn test(self,丁:C)->M{(self.0[丁/京]>>(丁%京))&1!=0}#[inline]fn set(&mut
self,丁:C){self.0[丁/京]|=1<<(丁%京);}#[inline]fn clear(&mut self,丁:C){self.0[丁/京]&=!(1<<(丁%京));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
佲(self)->[丩;3]{self.0}#[inline]fn count(self)->O{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 世(self,丧:G)->G{G([self.0[0]&!丧.0[0],self.0[1]&!丧.0[1],self.0[2]&!丧.0[2],])}#[inline]fn
iter(self)->侳{侳{伎:self.0,个:0,}}#[inline]fn 侦(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&倷)<<(京-Y)),(b>>Y)|((c&倷)<<(京-Y)),c>>Y,])}#[inline]fn 侥(self)->G{let[a,b,c]=self.0;G([(a<<Y)&仉,((b<<Y)&仉)|(a>>(京-Y)),((c<<Y)&仉)|(b>>(京-Y)),])}#[inline]fn
傮(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侵&仉,(b>>1)&!侵&仉,(c>>1)&!侵&仉,])}#[inline]fn 傯(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佸&仉,(b<<1)&!佸&仉,(c<<1)&!佸&仉,])}#[inline]fn
丏(self)->G{let 一=self;一.侦()|一.侥()|一.傮()|一.傯()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丧:G)->G{G([self.0[0]&丧.0[0],self.0[1]&丧.0[1],self.0[2]&丧.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丧:G)->G{G([self.0[0]|丧.0[0],self.0[1]|丧.0[1],self.0[2]|丧.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丧:G){*self=*self|丧;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::侱.世(self)}}struct 侳{伎:[丩;3],个:C,}impl Iterator for 侳{type Item=C;#[inline]fn
next(&mut self)->P<C>{let 一=self;while 一.个<3{let 仡=一.伎[一.个];if 仡!=0{一.伎[一.个]=仡&(仡-1);return Some(一.个*京+仡.trailing_zeros()as C);}一.个+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{五{丌:O,x:I,y:I},乏{丅:I,x:I,y:I},付{x:I,y:I},亢{x:I,y:I},}impl L{fn 凪(&self)->九{match*self{L::五{丌,x,y}=>format!("MOVE {} {x} {y}",丌),L::乏{丅,x,y}=>format!("TRAIN {} {x} {y}",丅),L::付{x,y}=>format!("BUILD MINE {x} {y}"),L::亢{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
兕(三:&[L])->九{if 三.is_empty(){return "WAIT".to_string();}let mut line=九::with_capacity(16*三.len());for(丐,丗)in 三.iter().enumerate(){if 丐>0{line.push(';');}line.push_str(&丗.凪());}line}#[derive(Clone,Copy,PartialEq,Default)]enum
仈{偈,凾,兑,#[default]侴,}impl 仈{fn 什(self)->I{match self{仈::偈=>1,_=>3,}}fn 來(self)->M{matches!(self,仈::兑|仈::侴)}fn 伣(self)->M{self==仈::侴}}const 亼:I=I::MAX;struct
仚{乿:G,valid:G,么:G,丛:Box<[I]>,丏:[[[I;4];Q];2],}thread_local!{static 僽:RefCell<P<Arc<仚>>> =const{RefCell::new(None)};}impl 仚{fn 凒(乿:G,么:G)->Arc<仚>{僽.with(|二|{let
mut 二=二.borrow_mut();if let Some(丯)=二.as_ref(){if 丯.乿==乿&&丯.么==么{return Arc::clone(丯);}}let 丯=Arc::new(仚::build(乿,么));*二=Some(Arc::clone(&丯));丯})}fn build(乿:G,么:G)->仚{let
丵=!乿;const 儫:[[(佴,佴);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 丏=[[[亼;4];Q];2];for(丂,义)in 儫.iter().enumerate(){for 丁 in
丵.iter(){let(x,y)=((丁%Y)as 佴,(丁/Y)as 佴);let mut 丝=0;for&(兵,其)in 义{let(傐,傑)=(x+兵,y+其);if(0..Y as 佴).contains(&傐)&&(0..Y as 佴).contains(&傑){let 丆=傑 as C*Y+傐
as C;if 丵.test(丆){丏[丂][丁][丝]=丆 as I;丝+=1;}}}}}let mut 丛=vec![亼;Q*Q].into_boxed_slice();let mut 俸=[0u8;Q];for 上 in 丵.iter(){let 亞=&mut 丛[上*Q..(上+1)*Q];亞[上]=0;俸[0]=上
as I;let(mut 伫,mut 倆)=(0,1);while 伫<倆{let 丁=俸[伫]as C;伫+=1;for&丆 in&丏[0][丁]{if 丆!=亼&&亞[丆 as C]==亼{亞[丆 as C]=亞[丁]+1;俸[倆]=丆;倆+=1;}}}}仚{乿,valid:丵,么,丛,丏,}}#[inline]fn
丛(&self,上:C,两:C)->I{self.丛[上*Q+两]}}const 儉:O=100;const 人:F=15;const 兆:[F;3]=[1,4,20];const U:[C;2]=[0,Q-1];#[derive(Clone,Copy,PartialEq)]enum 井{亽(C),倞,}#[derive(PartialEq)]enum
亁{俄,俁,侀,}#[derive(Clone)]struct J{map:Arc<仚>,久:仈,丘:[G;2],丄:[G;2],主:G,乷:G,丈:[G;2],丅:[G;3],仓:G,亠:[O;Q],下:[F;2],丢:[F;2],両:C,乙:O,仴:O,丣:P<井>,伏:M,}impl J{fn
凌(&self,丧:&J)->M{let 一=self;Arc::ptr_eq(&一.map,&丧.map)&&一.久==丧.久&&一.丘==丧.丘&&一.丄==丧.丄&&一.主==丧.主&&一.乷==丧.乷&&一.丈==丧.丈&&一.丅==丧.丅&&一.仓==丧.仓&&一.亠==丧.亠&&一.下==丧.下&&一.丢==丧.丢&&一.両==丧.両&&一.乙==丧.乙&&一.仴==丧.仴&&一.丣==丧.丣}}fn
偹(mut 予:G,丘:G)->G{loop{let 丆=(予|予.丏())&丘;if 丆==予{return 予;}予=丆;}}fn 亱(丘:G,仯:C)->G{if!丘.test(仯){return G::T;}let mut 予=G::丁(仯);loop{let 丆=(予|予.丏())&丘;if
丆==予{return 予;}予=丆;}}impl J{fn 両(&self)->C{self.両}fn 乙(&self)->O{self.乙}fn 丣(&self)->P<井>{self.丣}fn 久(&self)->仈{self.久}fn 伲(&self,丂:C)->F{let 一=self;let
丈=一.丈[丂];一.下[丂]+10*F::from((丈&一.丅[0]).count())+20*F::from((丈&一.丅[1]).count())+30*F::from((丈&一.丅[2]).count())}fn 下(&self,丂:C)->F{self.下[丂]}fn 丢(&self,丂:C)->F{self.丢[丂]}fn
倍(&self,丂:C)->C{self.丈[丂].count()as C}fn map(&self)->&仚{&self.map}fn 丒(&self,丂:C)->G{self.丘[丂]}fn 丄(&self,丂:C)->G{self.丄[丂]}fn 丈(&self,丂:C)->G{self.丈[丂]}fn
仗(&self,丁:C)->P<(O,I)>{let 一=self;(一.丈[0]|一.丈[1]).test(丁).then(||(一.亠[丁],一.俯(丁)))}fn 亍(&self)->G{self.丈[self.両]&self.仓}fn 之(&self)->G{self.主}fn 书(&self)->G{self.乷}fn
佱(&self,丁:C)->P<I>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.俯(丁))}fn 似(&self,丅:I)->G{debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);self.丅[C::from(丅)-1]}fn
亠(&self,丁:C)->P<O>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.亠[丁])}fn 凗(&mut self,丂:C){let 一=self;if 一.伏{debug_assert_eq!(一.丄,[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])]);}else{一.丄=[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])];一.伏=true;}let
兮=一.丈[丂].世(一.丄[丂]);一.俻(兮);一.偠();一.下[丂]+=一.丢[丂];if 一.下[丂]<0{一.下[丂]=0;一.俻(一.丈[丂]);}一.仓|=一.丈[丂];}fn 偠(&mut self){for 丂 in 0..2{self.偟(丂);}}fn 偟(&mut self,丂:C){let
一=self;let 丄=一.丄[丂];let 丈=丄&一.丈[丂];let mut 丢=F::from(丄.count())+4*F::from((丄&一.主).count());for(丅,凲)in 兆.iter().enumerate(){丢-=凲*F::from((丈&一.丅[丅]).count());}一.丢[丂]=丢;}fn
伨(&mut self){let 一=self;if 一.丣.is_some(){return;}if 一.両==1{if 一.乙>=儉{一.丣=Some(match 一.伲(0).cmp(&一.伲(1)){std::cmp::Ordering::Greater=>井::亽(0),std::cmp::Ordering::Less=>井::亽(1),std::cmp::Ordering::Equal=>井::倞,});return;}一.乙+=1;}一.両=1-一.両;一.凗(一.両);}fn
佥(&mut self,三:&[L]){let 一=self;if 一.丣.is_some(){return;}let 俧=一.仴;for&丗 in 三{if 一.兴(丗,俧){continue;}一.乖(丗);if 一.丣.is_some(){return;}}一.伨();}fn 兴(&self,丗:L,俧:O)->M{let
一=self;match 丗{L::五{丌,x,y}=>{一.伥(x,y).is_none()||丌>=俧||一.偰(一.両,丌).is_none()}L::乏{丅,x,y}=>{一.伥(x,y).is_none()||丅==0||丅>一.久.什()}L::付{x,y}|L::亢{x,y}=>{一.伥(x,y).is_none()}}}#[inline]fn
伥(&self,x:I,y:I)->P<C>{let(x,y)=(C::from(x),C::from(y));(x<Y&&y<Y&&!self.map.乿.test(y*Y+x)).then_some(y*Y+x)}fn 偰(&self,丂:C,丌:O)->P<C>{self.丈[丂].iter().find(|&丁|self.亠[丁]==丌)}#[inline]fn
俯(&self,丁:C)->I{if self.丅[0].test(丁){1}else if self.丅[1].test(丁){2}else{3}}fn 兝(&self,亏:C)->G{let 书=self.乷&self.丘[亏];let 丄=self.丄[亏];书|(丄&(丄&书).丏())}fn
乊(&self,丂:C,丅:I)->G{let 一=self;debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);let 亏=1-丂;let 丈=一.丈[0]|一.丈[1];let 养=一.伆();let 凯=match
丅{1 if 一.久==仈::偈=>一.丅[1]|一.丅[2],1=>丈,2=>一.丅[1]|一.丅[2],_=>G::T,};let 乊=养|一.丘[亏].世(凯);if 丅<3{乊.世(一.兝(亏))}else{乊}}fn 仳(&self,丂:C)->G{self.丄[丂]|self.丄[丂].丏()}fn
伆(&self)->G{let 一=self;let 丈=一.丈[0]|一.丈[1];let 冒=G::丁(U[0])|G::丁(U[1]);一.map.valid.世(丈|一.主|一.乷|冒)}fn 乖(&mut self,丗:L)->M{let 一=self;if 一.丣.is_some(){return
false;}let 丂=一.両;let 仭=match 丗{L::乏{丅,x,y}=>一.侬(丂,丅,x,y),L::五{丌,x,y}=>一.冨(丂,丌,x,y),L::付{x,y}=>一.build(丂,true,x,y),L::亢{x,y}=>一.build(丂,false,x,y),};let
Some(仭)=仭 else{return false;};match 仭{亁::俄=>{}亁::俁 if 一.伏=>{一.丄[丂]=偹(一.丄[丂],一.丘[丂]);}亁::侀 if 一.伏=>{一.丄[丂]=偹(一.丄[丂],一.丘[丂]);一.丄[1-丂]=亱(一.丘[1-丂],U[1-丂]);}亁::俁=>一.丄[丂]=亱(一.丘[丂],U[丂]),亁::侀=>{一.丄=[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])];}}debug_assert!(!一.伏||一.丄==[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])]);if
仭==亁::侀{一.偠();}else{一.偟(丂);}if!一.丘[0].test(U[0]){一.丣=Some(井::亽(1));}else if!一.丘[1].test(U[1]){一.丣=Some(井::亽(0));}true}fn 俻(&mut self,且:G){let 一=self;一.丈[0]=一.丈[0].世(且);一.丈[1]=一.丈[1].世(且);for
丅 in&mut 一.丅{*丅=丅.世(且);}一.仓=一.仓.世(且);}fn 傿(&mut self,丂:C,丁:C)->亁{let 一=self;一.俻(G::丁(丁));一.主.clear(丁);一.乷.clear(丁);let 亏=1-丂;if 一.丘[亏].test(丁){一.丘[亏].clear(丁);一.丘[丂].set(丁);亁::侀}else
if 一.丘[丂].test(丁){亁::俄}else{一.丘[丂].set(丁);亁::俁}}fn 侬(&mut self,丂:C,丅:I,x:I,y:I)->P<亁>{let 一=self;if 丅==0||丅>一.久.什(){return None;}let 丁=一.伥(x,y)?;let 不=10*F::from(丅);if
一.下[丂]<不||!一.仳(丂).test(丁)||!一.乊(丂,丅).test(丁){return None;}let 仭=一.傿(丂,丁);一.傝(丂,丅,丁,一.仴);一.仴=一.仴.saturating_add(1);一.下[丂]-=不;Some(仭)}fn 傝(&mut self,丂:C,丅:I,丁:C,丌:O){self.丈[丂].set(丁);self.丅[C::from(丅)-1].set(丁);self.亠[丁]=丌;}fn
冨(&mut self,丂:C,丌:O,x:I,y:I)->P<亁>{let 一=self;let 与=一.伥(x,y)?;let 上=一.偰(丂,丌)?;if!一.仓.test(上){return None;}let 丅=一.俯(上);let 丳=一.乊(丂,丅);let 乹=一.map.丏[丂][上];if
乹.contains(&(与 as I))&&!丳.test(与){return None;}let mut 丑=一.map.丛(上,与);let mut 何=None;for&丆 in 乹.iter().take_while(|&&丆|丆!=亼){let 丆=C::from(丆);let 丛=一.map.丛(丆,与);if
丛<丑&&丳.test(丆){丑=丛;何=Some(丆);}}let 何=何?;let 仭=一.傿(丂,何);一.丈[丂].clear(上);一.丅[C::from(丅)-1].clear(上);一.仓.clear(上);一.傝(丂,丅,何,丌);Some(仭)}fn build(&mut self,丂:C,主:M,x:I,y:I)->P<亁>{let
一=self;let 俍=if 主{一.久.來()}else{一.久.伣()};let 丁=一.伥(x,y)?;let 冰=一.map.么.test(丁);if!俍||一.下[丂]<人||冰!=主||!一.丘[丂].test(丁)||!一.仳(丂).test(丁)||!一.伆().test(丁){return
None;}if 主{一.主.set(丁);}else{一.乷.set(丁);}一.下[丂]-=人;Some(亁::俄)}}const 儅:F=1000000000;const 侽:F=0;const 儌:F=1;const 兀:F=2;impl J{fn read(伭:&str,丕:&str,久:仈,乙:O,)->Result<J,九>{let
mut 么=K::new();let mut 乚=伭.lines();let 丝=俞(&mut 乚,"mine spot count")?;for _ in 0..丝{let[x,y]=仢(伳(&mut 乚,"a mine spot")?,"a mine spot")?;么.push((侌(x)?,侌(y)?));}偬(乚,"the initial input")?;let
mut 乚=丕.lines();let mut 俩=[0i64;4];for(中,乸)in 俩.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[俶]=仢(伳(&mut 乚,乸)?,乸)?;if 俶.abs()>儅{return
Err(format!("{}: {} is out of range",乸,俶));}*中=俶;}let mut 乿=G::T;let mut 且=[G::T;2];let mut 丄=[G::T;2];for y in 0..Y{let 亞=伳(&mut 乚,"a map row")?.trim();if
亞.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,亞));}for(x,佩)in 亞.bytes().enumerate(){let 丁=y*Y+x;match 佩{b'#'=>乿.set(丁),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亐=C::from(佩==b'X'||佩==b'x');且[亐].set(丁);if 佩.is_ascii_uppercase(){丄[亐].set(丁);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佩 as char))}}}}let
兠=俞(&mut 乚,"building count")?;let mut 交=K::new();for _ in 0..兠{let 仢=仢(伳(&mut 乚,"a building")?,"a building")?;交.push(仢);}let 倍=俞(&mut 乚,"unit count")?;let
mut 丈=K::new();for _ in 0..倍{let 仢=仢(伳(&mut 乚,"a unit")?,"a unit")?;丈.push(仢);}偬(乚,"the turn's input")?;let 傗=交.iter().find(|偔|偔[0]==0&&偔[1]==侽).ok_or("the bot's own HQ is not among the buildings")?;let
偽=俖(傗[2],傗[3],乿)?;let 丂=U.iter().position(|&仯|仯==偽).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",偽))?;let mut 傰=G::T;for(x,y)in 么{if
乿.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}傰.set(y*Y+x);}let 俋=|亐:C|if 亐==0{丂}else{1-丂};let mut l=J{map:仚::凒(乿,傰),久,丘:[G::T;2],丄:[G::T;2],主:G::T,乷:G::T,丈:[G::T;2],丅:[G::T;3],仓:G::T,亠:[0;Q],下:[0;2],丢:[0;2],両:丂,乙,仴:1,丣:None,伏:false,};for
亐 in 0..2{let 仅=俋(亐);l.丘[仅]=且[亐];l.丄[仅]=丄[亐];l.下[仅]=俩[2*亐];l.丢[仅]=俩[2*亐+1];}let mut 供=G::T;for[仅,乺,x,y]in 交{let 亐=傤(仅)?;let 丁=俖(x,y,乿)?;if!且[亐].test(丁){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 供.test(丁){return Err(format!("two buildings at ({x}, {y})"));}供.set(丁);match 乺{侽
if 丁==U[俋(亐)]=>{}侽=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}儌=>l.主.set(丁),兀=>l.乷.set(丁),_=>return Err(format!("unknown building type {}",乺)),}}let
mut 乑=G::T;let mut 侙=0u32;for[仅,丌,丅,x,y]in 丈{let 亐=傤(仅)?;let 丁=俖(x,y,乿)?;if!且[亐].test(丁){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
乑.test(丁){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&丅){return Err(format!("unit level {} is not 1, 2 or 3",丅));}let 丌=O::try_from(丌).map_err(|_|format!("unit id {} is out of range",丌))?;if
乑.iter().any(|丧|l.亠[丧]==丌){return Err(format!("two units have id {}",丌));}乑.set(丁);l.丈[俋(亐)].set(丁);l.丅[丅 as C-1].set(丁);l.亠[丁]=丌;侙=侙.max(丌);}if!乑.is_empty(){l.仴=侙.checked_add(1).ok_or_else(||format!("unit id {} is out of range",侙))?;}l.仓=l.丈[丂];l.伏=l.丄==[亱(l.丘[0],U[0]),亱(l.丘[1],U[1])];Ok(l)}}fn
伳<'a>(乚:&mut Lines<'a>,乸:&str)->Result<&'a str,九>{乚.next().ok_or_else(||format!("the text ends before {}",乸))}fn 偬(mut 乚:Lines<'_>,乸:&str)->Result<(),九>{match
乚.find(|line|!line.trim().is_empty()){Some(line)=>Err(format!("extra text after the end of {}: {line:?}",乸)),None=>Ok(()),}}fn 仢<const N:C>(line:&str,乸:&str)->Result<[F;N],九>{let
mut 佲=line.split_whitespace();let mut 僋=[0i64;N];for 中 in&mut 僋{let 伿=佲.next().ok_or_else(||format!("{}: expected {N} numbers in {line:?}",乸))?;*中=伿.parse().map_err(|_|format!("{}: {:?} is not an integer",乸,伿))?;}if
佲.next().is_some(){return Err(format!("{}: expected {N} numbers in {line:?}",乸));}Ok(僋)}fn 俞(乚:&mut Lines<'_>,乸:&str)->Result<C,九>{let[丝]=仢(伳(乚,乸)?,乸)?;C::try_from(丝).ok().filter(|&丝|丝<=Q).ok_or_else(||format!("{}: {} is out of range",乸,丝))}fn
侌(中:F)->Result<C,九>{C::try_from(中).ok().filter(|&中|中<Y).ok_or_else(||format!("coordinate {} is off the map",中))}fn 俖(x:F,y:F,乿:G)->Result<C,九>{let 丁=侌(y)?*Y+侌(x)?;if
乿.test(丁){return Err(format!("({x}, {y}) is a void cell"));}Ok(丁)}fn 傤(仅:F)->Result<C,九>{match 仅{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",仅)),}}#[derive(Clone,Copy,PartialEq)]enum
仩{亖,倒,}#[derive(Clone,Copy)]struct Settings1{倁:I,倀:I,俚:F,仰:F,俣:C,侎:I,倇:M,reserve:M,俤:M,亄:仩,fill:M,举:Z,}impl Settings1{const DEFAULT:Settings1=Settings1{倁:3,倀:1,俚:4,仰:2,俣:2,侎:2,倇:true,reserve:true,俤:true,亄:仩::亖,fill:true,举:Z::们,};}const
俊:F=1000;const 俉:F=10;fn 倏(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俷(l:&mut J,丗:L,万:&mut Vec<L>)->M{let 介=l.乖(丗);if 介{万.push(丗);}介}fn 倅(l:&mut J,上:C,两:C,万:&mut
Vec<L>)->M{let Some((丌,_))=l.仗(上)else{return false;};let(x,y)=倏(两);俷(l,L::五{丌,x,y},万)}fn 凡(l:&J,乒:&企,乌:&Settings1,丠:C,)->K<C>{let 七=l.両();let 严=为(l,l.丒(七));let
业=为(l,l.丒(1-七));let 仃=l.map().valid.世(l.丒(0)|l.丒(1));let 傢=|c:C|严[c]!=I::MAX&&业[c]!=I::MAX;let mut 丶:K<C> =乒.伐().世(l.丒(七)).iter().filter(|&c|傢(c)).collect();let
乽=乌.举.乻(七);丶.sort_by_key(|&c|(严[c],亟(乽,c)));let mut 乘:K<C> =仃.iter().filter(|&c|傢(c)&&严[c].abs_diff(业[c])<=乌.倀).collect();乘.sort_by_key(|&c|(严[c].abs_diff(业[c]),严[c],亟(乽,c)));let
mut 万:K<C> =K::new();for 丁 in 丶.into_iter().chain(乘){if 万.len()>=丠{break;}let 伈=万.iter().all(|&t|l.map().丛(t,丁)>=乌.倁);let 兦=乒.伐().test(丁);if!万.contains(&丁)&&(兦||伈){万.push(丁);}}万}fn
冓(不:&[K<F>])->K<C>{let n=不.len();let 傁=F::MAX/4;let mut u=vec![0i64;n+1];let mut v=vec![0i64;n+1];let mut p=vec![0usize;n+1];let mut 僎=vec![0usize;n+1];for
i in 1..=n{p[0]=i;let mut 仠=0usize;let mut 你=vec![傁;n+1];let mut 倎=vec![false;n+1];loop{倎[仠]=true;let 偿=p[仠];let mut 仮=傁;let mut 佛=0usize;for j in 1..=n{if!倎[j]{let
乀=不[偿-1][j-1]-u[偿]-v[j];if 乀<你[j]{你[j]=乀;僎[j]=仠;}if 你[j]<仮{仮=你[j];佛=j;}}}for j in 0..=n{if 倎[j]{u[p[j]]+=仮;v[j]-=仮;}else{你[j]-=仮;}}仠=佛;if p[仠]==0{break;}}loop{let
佛=僎[仠];p[仠]=p[佛];仠=佛;if 仠==0{break;}}}let mut 万=vec![0usize;n];for j in 1..=n{if p[j]>0{万[p[j]-1]=j-1;}}万}#[derive(Clone,Copy)]enum 份{佋(C),俈,}fn 亓(l:&J)->G{let
七=l.両();(l.仳(七)&l.乊(七,1)).世(l.丒(七))}fn 冹(l:&J,举:&Z)->C{佰(l,举,乨::亖).iter().filter(|c|matches!(c,L::乏{..})).count()}fn 丫(丁:C,丮:G)->O{(G::丁(丁).丏()&丮).count()}fn
偵(l:&J,乜:G,与:C,佝:I)->K<[F;Q]>{let 丵=l.map().valid;let mut 丑=[F::MIN;Q];丑[与]=0;let mut 了=vec![丑];for _ in 0..佝{let mut 丆=丑;for 丁 in 丵.iter(){for n in(G::丁(丁).丏()&丵).iter(){if
丑[n]>F::MIN{let 中=丑[n]+F::from(乜.test(n));if 中>丆[丁]{丆[丁]=中;}}}}丑=丆;了.push(丑);}了}fn 傛(l:&J,了:&[[F;Q]],乜:G,上:C,k:C,乽:M,)->G{let 丵=l.map().valid;let mut 万=G::T;let
mut 丁=上;let mut k=k.min(了.len()-1);while k>0&&了[k][丁]>0{let Some(丆)=(G::丁(丁).丏()&丵).iter().filter(|&n|了[k-1][n]>F::MIN).max_by_key(|&n|{(F::from(乜.test(n))+了[k-1][n],std::cmp::Reverse(亟(乽,n)),)})else{break;};if
乜.test(丆){万.set(丆);}丁=丆;k-=1;}万}fn 丕(l:&J,乌:&Settings1)->K<L>{let 七=l.両();let 乒=企::of(l);let mut 专=l.clone();let mut 万=K::new();let 业=为(l,l.丒(1-七));let
乽=乌.举.乻(七);let 丈:K<C> =僃(乽,l.亍());let 偷=(l.下(七)/俉).max(0)as C;let 仇=match 乌.亄{仩::亖=>冹(l,&乌.举).min(偷),仩::倒=>偷,};let mut 位:K<份> =丈.iter().map(|&c|份::佋(c)).collect();位.extend(std::iter::repeat_n(份::俈,仇));let
亥=凡(l,&乒,乌,位.len()+乌.俣);let 凬=亓(l);let 丶=乒.伐();let n=位.len().max(亥.len());let mut 不=vec![vec![0i64;n];n];for(亞,&与)in 亥.iter().enumerate(){for(佑,仹)in 不[亞].iter_mut().enumerate(){let
Some(&兔)=位.get(佑)else{*仹=俊;continue;};let 侇=match 兔{份::佋(丁)=>{let d=l.map().丛(丁,与);if d==I::MAX{None}else{Some(F::from(d)-1)}}份::俈=>凬.iter().map(|c|l.map().丛(c,与)).filter(|&d|d!=I::MAX).min().map(F::from),};*仹=match
侇{None=>俊,Some(侇)=>{let 丱=F::from(业[与])-1;let 仰=乌.仰*(侇-丱).max(0);let 俒=if 丶.test(与){乌.俚}else{0};(侇+仰-俒).max(0)}};}}let 兗=冓(&不);let mut 俨:K<(C,C)> =K::new();let
mut 倊:K<(F,C)> =K::new();for(亞,&与)in 亥.iter().enumerate(){let 佑=兗[亞];if 不[亞][佑]>=俊{continue;}match 位.get(佑){Some(份::佋(丁))=>俨.push((*丁,与)),Some(份::俈)=>倊.push((不[亞][佑],与)),None=>{}}}let
mut 丮=l.map().valid.世(l.丒(0)|l.丒(1));let mut 傎:K<C> =K::new();let mut 侤=G::T;let 仄=|丁:C|{let 丅=l.佱(丁).unwrap_or(1);let 佪=丮|l.丒(1-七);(G::丁(丁).丏()&佪&l.乊(七,丅)).count()};俨.sort_by_key(|&(丁,与)|{let
冃=if 乌.俤{仄(丁)}else{0};(冃,l.map().丛(丁,与),亟(乽,丁),)});for&(上,与)in&俨{let Some(丅)=专.佱(上)else{continue;};let 丳=专.乊(七,丅);let d=专.map().丛(上,与);let 乜=(丮|专.丒(1-七)).世(侤);let
佝=d.saturating_add(乌.侎);let 了=偵(&专,乜,与,佝.saturating_sub(1));let 伢=了[了.len()-1];let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|伢[c]>F::MIN).max_by_key(|&c|{let
全=d.saturating_sub(专.map().丛(c,与));let 佪=丮.test(c)||专.丒(1-七).test(c);(佪&&乌.倇,F::from(乜.test(c))+伢[c],全,丫(c,丮),std::cmp::Reverse(亟(乽,c)),)}).filter(|&c|{丮.test(c)||专.丒(1-七).test(c)||专.map().丛(c,与)<d});if
let Some(两)=丆{if 倅(&mut 专,上,两,&mut 万){丮.clear(两);傎.push(上);if 乌.reserve{侤|=傛(&专,&了,乜,两,了.len()-1,乽);}}}}let 严=为(l,l.丒(七));let mut 乇=G::T;for c in 丮.iter(){if
严[c]<=业[c]{乇.set(c);}}for&上 in&丈{if 傎.contains(&上)||!专.亍().test(上){continue;}let Some(丅)=专.佱(上)else{continue;};let 丳=专.乊(七,丅);let 佪=(G::丁(上).丏()&丮&丳).iter().max_by_key(|&c|{(丫(c,丮),业[c]==I::MAX,std::cmp::Reverse(亟(乽,c)),)});if
let Some(两)=佪{if 倅(&mut 专,上,两,&mut 万){丮.clear(两);}continue;}let 丟=[乇&丮,丮].into_iter().find_map(|且|{且.iter().min_by_key(|&c|(专.map().丛(上,c),亟(乽,c)))});if
let Some(丟)=丟{let d=专.map().丛(上,丟);let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|专.map().丛(c,丟)<d).min_by_key(|&c|亟(乽,c));if let Some(两)=丆{倅(&mut 专,上,两,&mut
万);}}}倊.sort_by_key(|&(不,与)|(不,亟(乽,与)));let mut 俱=0usize;for&(_,与)in&倊{if 专.下(七)<俉{break;}let 且=亓(&专);let Some(丼)=且.iter().map(|c|专.map().丛(c,与)).min()else{break;};let
乜=(丮|专.丒(1-七)).世(侤);let 了=偵(&专,乜,与,丼.saturating_add(乌.侎));let 伢=了[了.len()-1];let 丁=且.iter().filter(|&c|专.map().丛(c,与)==丼).max_by_key(|&c|{(伢[c],丫(c,丮),std::cmp::Reverse(亟(乽,c)),)});let
Some(丁)=丁 else{break;};let(x,y)=倏(丁);if 俷(&mut 专,L::乏{丅:1,x,y},&mut 万){丮.clear(丁);俱+=1;if 乌.reserve{侤|=傛(&专,&了,乜,丁,了.len()-1,乽);}}}if 乌.fill&&乌.亄==仩::亖{while
俱<仇&&专.下(七)>=俉{let 丁=(亓(&专)&丮).iter().max_by_key(|&c|{(丫(c,丮),std::cmp::Reverse(业[c]),std::cmp::Reverse(亟(乽,c)),)});let Some(丁)=丁 else{break;};let(x,y)=倏(丁);if!俷(&mut
专,L::乏{丅:1,x,y},&mut 万){break;}丮.clear(丁);俱+=1;}}万}const 僴:F=15;const 儎:F=6;const 偄:F=10;const 儤:I=3;const 儳:M=false;const 價:F=0;const fn 侗(丂:C)->C{if
丂==0{1}else{Q-2}}const fn 亟(乻:M,丁:C)->C{if 乻{Q-1-丁}else{丁}}fn 僃(乻:M,且:G)->K<C>{let mut 万:K<C> =且.iter().collect();if 乻{万.reverse();}万}#[derive(Clone,Copy)]struct
Z{open:F,例:F,偣:I,俫:F,佚:F,傊:F,佧:I,偢:F,偡:F,佌:F,伪:F,伺:F,乭:F,伮:F,仼:F,伃:F,侩:M,侚:M,侗:F,}impl Z{const fn 乻(&self,丂:C)->M{if 丂==1{self.侩}else{self.侚}}const 们:Z=Z{open:3,例:2,偣:12,俫:4,佚:僴,傊:儎,佧:儤,偢:2,偡:2,佌:0,伪:0,伺:0,乭:0,伮:0,仼:0,伃:0,侩:儳,侚:false,侗:價,};const
fn 击(self,伪:F,伺:F,乭:F)->Z{Z{伪,伺,乭,..self}}const fn 出(self,伮:F,仼:F)->Z{Z{伮,仼,..self}}}fn 佳(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 为(l:&J,上:G)->[I;Q]{let mut
乓=[I::MAX;Q];let 丵=l.map().valid;let mut 乘=上&丵;let mut 乑=乘;let mut d=0u8;while!乘.is_empty(){for 丁 in 乘.iter(){乓[丁]=d;}let 丆=(乘.丏()&丵).世(乑);乑|=丆;乘=丆;d=d.saturating_add(1);}乓}fn
冉(l:&J)->I{let 乓=为(l,l.丒(0));l.丒(1).iter().map(|丁|乓[丁]).min().unwrap_or(I::MAX)}struct 仫<'a>{举:&'a Z,七:C,theirs:[I;Q],伻:[I;Q],free:G,乇:G,ours:G,么:G,丈:G,}impl
仫<'_>{fn new<'a>(l:&J,举:&'a Z)->仫<'a>{let 七=l.両();let 主=为(l,l.丒(七));let 业=为(l,l.丒(1-七));let 伻=为(l,G::丁(U[1-七]));let 丮=l.map().valid.世(l.丒(0)|l.丒(1));let
mut 乇=G::T;for 丁 in 丮.iter(){if 主[丁]<=业[丁]{乇.set(丁);}}仫{举,七,theirs:业,伻,free:丮,乇,ours:l.丒(七),么:l.map().么,丈:l.丈(七),}}fn value(&self,丁:C)->F{let 一=self;let
p=一.举;let 丫=F::from((G::丁(丁).丏()&一.free).count());let 亮=p.偣;let 例=F::from(亮)-F::from(一.theirs[丁].min(亮));let 仯=if p.俫>0{F::from(一.伻[丁].min(30))/p.俫}else{0};let
丘=F::from((G::丁(丁).丏()&一.ours).count());let line=if 丘<=1{p.伺}else{0};let 乭=if 一.么.test(丁){p.乭}else{0};let 乭=if 丁==侗(一.七)&&一.么.test(丁){乭+p.侗}else{乭};let
侨=if 丫==0{p.伮}else{0};let 仼=p.仼*(22-F::from(一.伻[丁].min(22)));let 伃=p.伃*F::from((G::丁(丁).丏()&一.丈).count());p.open*丫+p.例*例-仯+p.伪*丘-line+乭-侨+仼-伃}fn 丑(&self,且:G)->P<C>{let
乽=self.举.乻(self.七);且.iter().max_by_key(|&丁|(self.value(丁),std::cmp::Reverse(亟(乽,丁))))}fn 俜(&mut self,丁:C){let 一=self;一.free.clear(丁);一.乇.clear(丁);一.ours.set(丁);一.丈.set(丁);}}fn
佤(l:&mut J,丗:L,万:&mut Vec<L>)->M{let 介=l.乖(丗);if 介{万.push(丗);}介}fn 債(l:&mut J,上:C,两:C,万:&mut Vec<L>)->M{let Some((丌,_))=l.仗(上)else{return false;};let(x,y)=佳(两);佤(l,L::五{丌,x,y},万)}fn
凰(h:F,k:F)->F{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-偄}fn 凉(l:&J,举:&Z)->K<L>{佰(l,举,乨::亖)}#[derive(Clone,Copy,PartialEq)]enum 乨{亖,仙{之:I,丈:I},}fn 佰(l:&J,举:&Z,亄:乨)->K<L>{let
mut 专=l.clone();let mut 丕=仫::new(l,举);let mut 万=K::new();仁(&mut 专,&mut 丕,&mut 万);match 亄{乨::亖=>净(&mut 专,&mut 丕,&mut 万),乨::仙{之,丈}=>{冁(&mut 专,&mut 丕,之,丈,&mut
万)}}万}fn 仁(l:&mut J,丕:&mut 仫<'_>,万:&mut Vec<L>){let 七=丕.七;let mut 仟:K<C> =K::new();loop{let 丳=l.乊(七,1);let mut 伒:P<(O,C)> =None;for 上 in 僃(丕.举.乻(七),l.亍()){if
仟.contains(&上){continue;}let 仄=(G::丁(上).丏()&丕.free&丳).count();if 仄==0{仟.push(上);}else if 伒.is_none_or(|(n,_)|仄<n){伒=Some((仄,上));}}let Some((_,上))=伒 else{break;};丕.丈.clear(上);match
丕.丑(G::丁(上).丏()&丕.free&丳){Some(两)if 債(l,上,两,万)=>丕.俜(两),_=>{丕.丈.set(上);仟.push(上);}}}for 上 in 仟{if!l.亍().test(上){continue;}let 与=[丕.乇,丕.free].into_iter().find_map(|且|{且.iter().min_by_key(|&丁|{(l.map().丛(上,丁),亟(丕.举.乻(七),丁),)})});if
let Some(与)=与{債(l,上,与,万);}}}fn 净(l:&mut J,丕:&mut 仫<'_>,万:&mut Vec<L>){let 七=丕.七;let p=丕.举;let h=(p.佚-F::from(l.乙())).max(p.傊);let 凨=(F::from(冉(l))-p.偢).max(0)/p.偡.max(1)+p.佌;loop{let
下=l.下(七);let 丈=l.倍(七)as F;let 伖=F::from(丕.乇.count());let 丁=丕.丑(l.仳(七)&丕.free&l.乊(七,1));let 僈=凰(h,(伖/(丈+1)).min(凨));let 偙=丁.is_some()&&下>=偄&&僈>0;let 傋=4*h-人;let
乭=傌(l,丕);let 兣=乭.is_some()&&下>=人&&傋>0;if 兣&&(!偙||傋>=僈){let(x,y)=佳(乭.unwrap_or_default());if 佤(l,L::付{x,y},万){continue;}break;}let Some(丁)=丁.filter(|_|偙)else{break;};let(x,y)=佳(丁);if!佤(l,L::乏{丅:1,x,y},万){break;}丕.俜(丁);}}fn
傌(l:&J,丕:&仫<'_>)->P<C>{let 七=丕.七;(l.map().么&l.丄(七)&l.伆()).iter().filter(|&乭|丕.theirs[乭]>丕.举.佧).min_by_key(|&乭|{(l.map().丛(U[七],乭),亟(丕.举.乻(七),乭),)})}fn
冁(l:&mut J,丕:&mut 仫<'_>,之:I,丈:I,万:&mut Vec<L>,){let 七=丕.七;for _ in 0..之{let Some(乭)=傌(l,丕)else{break;};let(x,y)=佳(乭);if!佤(l,L::付{x,y},万){break;}}for _
in 0..丈{let Some(丁)=丕.丑(l.仳(七)&丕.free&l.乊(七,1))else{break;};let(x,y)=佳(丁);if!佤(l,L::乏{丅:1,x,y},万){break;}丕.俜(丁);}}fn 乐(l:&J)->M{if l.丣().is_some(){return
false;}let 七=l.両();let 下=l.下(七);let 串=伛::new(l,七,true);l.丒(1-七).iter().any(|丁|串.不[丁]<=下)}#[derive(Clone,Copy)]struct 乎{乧:I,亄:乨,}const 倐:I=I::MAX;const
僚:[乨;8]=[乨::亖,乨::仙{之:0,丈:0},乨::仙{之:0,丈:1},乨::仙{之:0,丈:2},乨::仙{之:0,丈:倐,},乨::仙{之:1,丈:0},乨::仙{之:1,丈:1},乨::仙{之:1,丈:倐,},];struct 侷<'a>{丸:&'a[Z],仲:Z,rest:乎,仞:P<乯>,乌:Settings2,}impl
侷<'_>{fn 举(&self,丞:乎)->&Z{&self.丸[C::from(丞.乧)%self.丸.len()]}fn 三(&self,l:&J,丞:乎)->K<L>{佰(l,self.举(丞),丞.亄)}}fn 兒(l:&J,三:&[L],仲:&Z)->(J,M){let mut 丆=l.clone();丆.佥(三);if
丆.丣().is_some()||乐(&丆){return(丆,true);}let 乥=凉(&丆,仲);丆.佥(&乥);let 代=丆.丣().is_some()||乐(&丆)||丆.乙()>倚;(丆,代)}fn 冿(l:&J,丙:&[乎],伄:&侷<'_>)->K<丩>{let 七=l.両();let
mut 作=vec![佨(l,七)];let mut 云=l.clone();for 丕 in 0..倚 as C{let 丞=丙.get(丕).copied().unwrap_or(伄.rest);let 三=伄.三(&云,丞);let(丆,代)=兒(&云,&三,&伄.仲);if 代{break;}云=丆;作.push(佨(&云,七));}作}fn
佨(l:&J,七:C)->丩{let mut hash:丩=0xcbf29ce484222325;let mut 俲=|伿:丩|hash=(hash^伿).wrapping_mul(0x0100000001b3);for(几,乗)in[l.丒(七),l.丈(七),l.之()].into_iter().enumerate(){for
丁 in 乗.iter(){俲(((几 as 丩)<<8)|丁 as 丩);}俲(0xff);}俲(l.下(七)as 丩);hash}enum 亭{伞{临:C,亊:C,乃:仧,侣:O,},佶(Settings1),}enum 伀{倵,候,}struct 事{亷:亭,丸:K<Z>,仲:Z,丙:K<乎>,侐:K<丩>,伓:C,丬:O,佭:伀,代:M,}impl
事{fn new(亷:亭,丸:K<Z>,仲:Z)->事{事{亷,丸,仲,丙:K::new(),侐:K::new(),伓:0,丬:0,佭:伀::倵,代:false,}}fn 凼(mut self,佭:伀)->事{self.佭=佭;self}fn 冼(&mut self,l:&J)->M{let 一=self;let
凔=matches!(一.亷,亭::伞{..}|亭::佶(_));let 冾=!凔&&一.丬>0&&一.伓>=一.侐.len();if!一.代&&(冾||乐(l)){一.代=true;}!一.代}fn end(&mut self){self.代=true;}fn 丕(&mut self,l:&J,仞:P<乯>)->K<L>{let
一=self;if 一.丬==0&&matches!(一.亷,亭::伞{..}){let 七=l.両();let 兖=match 一.佭{伀::倵=>false,伀::候=>七==1,};if 兖{let 乻=冧(l,七);for 举 in 一.丸.iter_mut(){if 七==1{举.侩=乻;}else{举.侚=乻;}}}}let
伄=侷{丸:&一.丸,仲:一.仲,rest:乎{乧:0,亄:乨::亖,},仞,乌:Settings2::DEFAULT,};if let 亭::佶(乌)=一.亷{一.丬+=1;一.伓+=1;return 丕(l,&乌);}let 七=l.両();let 冱=一.侐.get(一.伓)==Some(&佨(l,七));let
冀=matches!(一.亷,亭::伞{侣,..}if 侣>0&&l.乙()>=侣);if!冱||冀{let 亜=一.丬==0;一.丙=match 一.亷{亭::伞{临,亊,乃,..}=>{let 乃=&乃;let 乲=儝;let mut 义=丙(l,&一.丸,乲,临,亊,仞,乃,);义.resize(临,乲);义}亭::佶(_)=>K::new(),};一.侐=match
一.亷{亭::伞{..}=>凕(l,&一.丸,&一.丙),_=>冿(l,&一.丙,&伄),};一.伓=0;一.丬+=1;}let 丞=一.丙.get(一.伓).copied().unwrap_or(伄.rest);一.伓+=1;伄.三(l,丞)}}fn 凕(l:&J,丸:&[Z],丙:&[乎])->K<丩>{let
七=l.両();let mut 作=K::with_capacity(丙.len());let mut 云=l.clone();for&丞 in 丙{if 云.丣().is_some(){break;}作.push(佨(&云,七));云=俌(&云,&三(&云,丸,丞));}作}const 倚:O=20;const
兂:F=3;#[derive(Clone,Copy)]struct Settings2{临:F,}impl Settings2{const DEFAULT:Settings2=Settings2{临:兂};}fn 义(l:&J,上:G)->[I;Q]{let 丵=l.map().valid;let mut
乓=[I::MAX;Q];let mut 乘=上&丵;let mut 乑=乘;let mut d=0u8;while!乘.is_empty(){for 丁 in 乘.iter(){乓[丁]=d;}let 丆=(乘.丏()&丵).世(乑);乑|=丆;乘=丆;d=d.saturating_add(1);}乓}fn
凴(l:&J,丂:C)->F{let 严=义(l,l.丄(丂));let 业=义(l,l.丄(1-丂));l.map().valid.iter().map(|丁|match 严[丁].cmp(&业[丁]){_ if 严[丁]==I::MAX=>0,std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}const
儦:[Z;27]=丸();const 儝:乎=乎{乧:16,亄:乨::亖,};const fn 丸()->[Z;27]{let 伪=[0,2,4];let 伺=[0,3,6];let 仼=[0,1,2];let mut 万=[Z::们;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let
伮=if g>0||t>0{4}else{0};万[i]=Z::们.击(伪[g],伺[t],0).出(伮,仼[w]);i+=1;}万}#[derive(Default)]struct 俅{且:F,丢:F,下:F,买:F,丷:F,佮:F,串:F,优:F,}#[derive(Clone,Copy)]struct
仧{且:F,丢:F,下:F,丷:F,买:F,佮:F,串:F,优:F,丶:F,伤:M,丽:亣,}#[derive(Clone,Copy,PartialEq)]enum 亣{倬,倜(侸),侺{亮:F},仾(仾),倘,}fn 凩(l:&J,丂:C)->[I;Q]{let 严=为(l,G::丁(U[丂]));let
业=为(l,G::丁(U[1-丂]));let mut 从=G::T;let mut 乇=G::T;for c in l.map().valid.iter(){if 严[c]==I::MAX||业[c]==I::MAX{continue;}if 严[c]==业[c]{从.set(c);}if 严[c]<=业[c]{乇.set(c);}}let
d=为(l,从);let mut 万=[I::MAX;Q];for c in 乇.iter(){万[c]=d[c];}万}fn 兜(l:&J,丂:C,从:&[I;Q])->F{let d=为(l,l.丄(丂));(0..Q).filter(|&c|从[c]!=I::MAX&&d[c]!=I::MAX).map(|c|match
d[c].cmp(&从[c]){std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仾{儗,}impl
仾{fn 伽(self,a:F,b:F,d:F)->F{let 仆=(a-b).abs()/2;match self{仾::儗=>a.min(d/2),}}}fn 冄(l:&J,丂:C,俥:仾)->[F;Q]{let 严=为(l,G::丁(U[丂]));let 业=为(l,G::丁(U[1-丂]));let
d=F::from(严[U[1-丂]]);let mut 万=[0;Q];for c in 0..Q{if 严[c]!=I::MAX&&业[c]!=I::MAX{万[c]=俥.伽(F::from(严[c]),F::from(业[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侸{儴(F),}impl 侸{fn 伽(self,仆:F)->F{match self{侸::儴(亩)=>(亩-仆).max(0).pow(2),}}}type 佽=[F;4];fn 减(l:&J,丂:C)->[F;Q]{struct 佂{丄:G,亘:[併;Q],乴:[併;Q],size:[F;Q],丷:[F;Q],任:併,}fn
众(d:&mut 佂,v:C){d.任+=1;d.亘[v]=d.任;d.乴[v]=d.任;d.size[v]=1;for w in(G::丁(v).丏()&d.丄).iter(){if d.亘[w]==0{众(d,w);d.size[v]+=d.size[w];d.乴[v]=d.乴[v].min(d.乴[w]);if
d.乴[w]>=d.亘[v]{d.丷[v]+=d.size[w];}}else{d.乴[v]=d.乴[v].min(d.亘[w]);}}}let mut d=佂{丄:l.丄(丂),亘:[0;Q],乴:[0;Q],size:[0;Q],丷:[0;Q],任:0,};let 乵=U[丂];if d.丄.test(乵){众(&mut
d,乵);}d.丷[乵]=0;d.丷}fn 凑(l:&J,丂:C)->俅{let 丄=l.丄(丂);let 丷=减(l,丂);let 伻=为(l,G::丁(U[1-丂]));let mut 万=俅{且:F::from(丄.count()),丢:l.丢(丂),下:l.下(丂),串:F::MAX,优:凴(l,丂)/2,..俅::default()};for
丁 in 丄.iter(){if 丷[丁]>0{万.买+=1;万.丷=万.丷.max(丷[丁]);}if 丁!=U[丂]&&(G::丁(丁).丏()&丄).count()<=1{万.佮+=1;}万.串=万.串.min(F::from(伻[丁]));}万}fn 凳(l:&J,丂:C,乃:&仧,佟:G)->F{let
伌=F::from((l.丒(丂)&佟).count());let s=凑(l,丂);let o=乃;o.且*s.且+o.丢*s.丢+o.下*s.下-o.丷*s.丷-o.买*s.买-o.佮*s.佮-o.串*s.串.min(30)+o.优*s.优+o.丶*伌}fn 伐(l:&J)->G{企::of(l).伐()}fn
冤(l:&J)->G{let 严=为(l,G::丁(U[0]));let 业=为(l,G::丁(U[1]));let mut 丿=G::T;for c in l.map().valid.iter(){if 严[c]!=I::MAX&&业[c]!=I::MAX&&严[c].abs_diff(业[c])<=2{丿.set(c);}}丿}fn
伕(l:&J)->[F;Q]{let a=为(l,G::丁(U[0]));let b=为(l,G::丁(U[1]));let mut 万=[F::MAX;Q];for c in 0..Q{if a[c]!=I::MAX&&b[c]!=I::MAX{万[c]=F::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伡{丶:G,丿:G,乧:[F;Q],伕:[F;Q],乘:G,front:[I;Q],}impl 伡{fn of(l:&J,乃:&仧)->伡{let 傆=matches!(乃.丽,亣::倬);let mut 乧=[0;Q];if let 亣::倜(兯)=乃.丽{for(w,仆)in 乧.iter_mut().zip(伕(l)){*w=if
仆==F::MAX{0}else{兯.伽(仆)};}}if let 亣::仾(俥)=乃.丽{乧=冄(l,l.両(),俥);}let(凇,乘)=match 乃.丽{亣::侺{..}=>{let r=伕(l);let mut f=G::T;for(c,&仆)in r.iter().enumerate(){if
仆==0{f.set(c);}}(r,f)}_=>([F::MAX;Q],G::T),};伡{乧,伕:凇,乘,front:if 乃.丽==亣::倘{凩(l,l.両())}else{[I::MAX;Q]},丶:if 乃.丶!=0||傆{企::of(l).伐()}else{G::T},丿:if 傆{冤(l)}else{G::T},}}}fn
伯(l:&J,丂:C,乃:&仧,乒:伡)->佽{let 伹=凳(l,丂,乃,乒.丶);match 乃.丽{亣::倜(_)|亣::仾(_)=>{let 丄=l.丄(丂);let 凷:F=丄.iter().map(|c|乒.乧[c]).sum();[F::from(丄.count()),凷,伹,0]}亣::侺{亮}=>{let
丄=l.丄(丂);let d=为(l,丄);let 伈:F=乒.乘.iter().map(|c|F::from(d[c]).min(亮)).sum();[F::from(丄.count()),-伈,伹,0]}亣::倘=>[F::from(l.丄(丂).count()),兜(l,丂,&乒.front),伹,0,],亣::倬=>{let
丒=l.丒(丂);let 丶=F::from((丒&乒.丶).count());let 丿=F::from((丒&乒.丿).count());match 乃.丽{_=>[F::from(l.丄(丂).count()),丶,丿,伹],}}}}fn 俌(l:&J,三:&[L])->J{let mut 丆=l.clone();丆.佥(三);if
丆.丣().is_none(){丆.佥(&[]);}丆}const 們:I=I::MAX;fn 三(l:&J,丸:&[Z],丞:乎)->K<L>{if 丞.乧==們{let 乌=Settings1{举:丸.first().copied().unwrap_or(Z::们),亄:if 丞.亄==乨::亖{仩::亖}else{仩::倒},..Settings1::DEFAULT};return
丕(l,&乌);}佰(l,&丸[C::from(丞.乧)%丸.len()],丞.亄,)}fn 傞(l:&J,丸:&[Z],丙:&[乎],乲:乎,临:C,)->J{let mut 云=l.clone();for 丕 in 0..临{if 云.丣().is_some(){break;}let 丞=丙.get(丕).copied().unwrap_or(乲);云=俌(&云,&三(&云,丸,丞));}云}fn
凚(l:&J,丸:&[Z],伤:M)->K<(乎,K<L>)>{let mut 万:K<(乎,K<L>)> =K::new();if 伤{for 亄 in[乨::亖,乨::仙{之:0,丈:I::MAX,},]{let 丞=乎{乧:們,亄,};let c=三(l,丸,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}for
乧 in 0..丸.len().min(C::from(I::MAX)){for&亄 in&僚{let 丞=乎{乧:乧 as I,亄,};let c=三(l,丸,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}万}fn 党(l:&J,丸:&[Z],乲:乎,临:C,亊:C,仞:P<乯>,乃:&仧,)->K<乎>{let
七=l.両();let 佣=||仞.is_some_and(|t|乯::now()>=t);let 乒=伡::of(l,乃);let 仔=|丙:&[乎]|伯(&傞(l,丸,丙,乲,临),七,乃,乒);let mut 丑:(佽,K<乎>)=(仔(&[]),K::new());let mut 乘:K<(J,K<乎>)>
=vec![(l.clone(),K::new())];for 亰 in 0..临{let mut 仝:K<(佽,J,K<乎>)> =K::new();let mut 乑:HashMap<丩,C> =HashMap::new();for(傏,丙)in&乘{if 佣(){break;}for(丞,c)in
凚(傏,丸,乃.伤){let 丆=俌(傏,&c);let mut 俙=丙.clone();俙.push(丞);let v=伯(&丆,七,乃,乒);let 伯=佨(&丆,七);match 乑.get(&伯){Some(&个)if 仝[个].0>=v=>{}Some(&个)=>仝[个]=(v,丆,俙),None=>{乑.insert(伯,仝.len());仝.push((v,丆,俙));}}}}if
仝.is_empty(){break;}仝.sort_by(|a,b|b.0 .cmp(&a.0));仝.truncate(亊);let 二=亰+1==临||佣();for(i,(_,_,丙))in 仝.iter().take(if 二{亊}else{1}).enumerate(){if i>0&&佣(){break;}let
v=仔(丙);if v>丑.0{丑=(v,丙.clone());}}if 二{break;}乘=仝.into_iter().map(|(_,s,p)|(s,p)).collect();}丑.1}fn 丙(l:&J,丸:&[Z],乲:乎,临:C,冣:C,仞:P<乯>,乃:&仧,)->K<乎>{let 七=l.両();let
乒=伡::of(l,乃);let 仔=|丙:&[乎]|伯(&傞(l,丸,丙,乲,临),七,乃,乒);let mut 丑:(佽,K<乎>)=(仔(&[]),K::new());let mut 亊=2;loop{let 乢=党(l,丸,乲,临,亊,仞,乃);let v=仔(&乢);if v>丑.0{丑=(v,乢);}let
佣=仞.is_some_and(|t|乯::now()>=t);if 佣||(仞.is_none()&&亊>=冣){break;}亊*=2;}丑.1}const 儬:O=7;fn 傘(丂:C,乻:M)->Z{Z{佧:I::MAX,伃:2,佚:18,佌:0,侩:乻&&丂==1,侚:乻&&丂==0,..Z::们}}fn
傧(l:&J,七:C,乻:M)->F{let mut l=l.clone();let 主=傘(七,乻);let 业=傘(1-七,false);loop{if l.丣().is_some()||l.乙()>=儬||乐(&l){break;}let 举=if l.両()==七{&主}else{&业};let
三=佰(&l,举,乨::亖);l.佥(&三);}let 严=为(&l,l.丄(七));let 丧=为(&l,l.丄(1-七));let mut 仂=0;for c in l.map().valid.iter(){match 严[c].cmp(&丧[c]){std::cmp::Ordering::Less=>仂+=1,std::cmp::Ordering::Greater=>仂-=1,std::cmp::Ordering::Equal=>{}}}仂}fn
冧(l:&J,七:C)->M{傧(l,七,true)>=傧(l,七,false)}const 僳:C=4+12;fn 临(俬:impl BufRead,mut 侞:impl Write,mut 俎:impl FnMut(&str,&str,O,乯)->九,)->Result<(),九>{let mut
乚=倭{傣:俬};let Some(亜)=乚.line()?else{return Ok(());};let mut 伭=format!("{}\n",亜);乚.take(丝(&亜,"mine spot count")?,&mut 伭)?;let mut 丕=0;loop{let Some(亜)=乚.line()?else{return
Ok(());};let 乍=乯::now();丕+=1;let mut 亹=format!("{}\n",亜);乚.take(僳-1,&mut 亹)?;for 乸 in["building count","unit count"]{let line=乚.傥()?;let n=丝(&line,乸)?;亹.push_str(&line);亹.push('\n');乚.take(n,&mut
亹)?;}let 俎=俎(&伭,&亹,丕,乍);writeln!(侞,"{}",俎).and_then(|()|侞.flush()).map_err(|伇|format!("turn {}: cannot write the answer: {}",丕,伇))?;}}struct 倭<R>{傣:R,}impl<R:BufRead>倭<R>{fn
line(&mut self)->Result<P<九>,九>{let mut line=九::new();match self.傣.read_line(&mut line){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(line.trim_end_matches(['\r','\n']).to_string())),Err(伇)=>Err(format!("cannot read input: {}",伇)),}}fn
傥(&mut self)->Result<九,九>{self.line()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:C,亹:&mut String)->Result<(),九>{for
_ in 0..n{亹.push_str(&self.傥()?);亹.push('\n');}Ok(())}}fn 丝(line:&str,乸:&str)->Result<C,九>{match line.trim().parse::<C>(){Ok(n)if n<=億=>Ok(n),_=>Err(format!("bad {} {line:?}",乸)),}}const
億:C=144;const 儼:F=3;const 僻:F=2;const 儈:C=16;fn 冺(l:&J,万:&mut Vec<L>){let 丂=l.両();let mut 亷=倶{s:l.clone(),丂,丱:1-丂,与:U[1-丂],侖:U[丂],丕:l.乙(),万,};亷.run();}struct
倶<'a>{s:J,丂:C,丱:C,与:C,侖:C,丕:O,万:&'a mut Vec<L>,}fn 侰(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俳(丌:O,丁:C)->L{let(x,y)=侰(丁);L::五{丌,x,y}}fn 僄(丅:I,丁:C)->L{let(x,y)=侰(丁);L::乏{丅,x,y}}impl
倶<'_>{fn run(&mut self){let 一=self;if 一.佞(){return;}一.仁();if 一.佞(){return;}一.交();一.仇();}fn 乓(&self,上:C,两:C)->F{F::from(self.s.map().丛(上,两))}fn 乖(&mut self,丗:L)->M{let
亅=self.s.乖(丗);if 亅{self.万.push(丗);}亅}fn 伾(&self,乄:&J)->M{乄.丣()==Some(井::亽(self.丂))}fn 佞(&mut self)->M{let 一=self;if 一.s.丣().is_some(){return false;}for
丁 in 一.s.亍().iter(){if 一.乓(丁,一.与)!=1{continue;}let Some((丌,_))=一.s.仗(丁)else{continue;};let 丗=俳(丌,一.与);let mut 乄=一.s.clone();if 乄.乖(丗)&&一.伾(&乄){return 一.乖(丗);}}let
Some(並)=一.入()else{return false;};let mut 乄=一.s.clone();if!並.iter().all(|&丗|乄.乖(丗))||!一.伾(&乄){return false;}for 丗 in 並{一.乖(丗);}true}fn 入(&self)->P<K<L>>{let
一=self;const 倠:F=F::MAX;let 亵=一.s.久().什();let 丳:K<G> =(1..=亵).map(|丅|一.s.乊(一.丂,丅)).collect();let 佘=|丁:C|{丳.iter().position(|乗|乗.test(丁)).map(|丐|(丐 as I+1,10*(丐
as F+1)))};let 丄=一.s.丄(一.丂);let mut 不=[倠;Q];let mut 习=[C::MAX;Q];let mut 亅=[false;Q];for 丁 in 丄.iter(){不[丁]=0;}loop{let mut 丆:P<C> =None;for 丁 in 0..Q{if!亅[丁]&&不[丁]<倠&&丆.is_none_or(|n|不[丁]<不[n]){丆=Some(丁);}}let
Some(丁)=丆 else{break;};if 不[丁]>一.s.下(一.丂){break;}亅[丁]=true;if 丁==一.与{break;}for&乹 in&一.s.map().丏[0][丁]{if 乹==亼{break;}let 乹=C::from(乹);if 亅[乹]||丄.test(乹){continue;}let
Some((_,件))=佘(乹)else{continue;};if 不[丁]+件<不[乹]{不[乹]=不[丁]+件;习[乹]=丁;}}}if 不[一.与]>一.s.下(一.丂){return None;}let mut 並=K::new();let mut 丁=一.与;while!丄.test(丁){let(丅,_)=佘(丁)?;並.push(僄(丅,丁));丁=习[丁];}並.reverse();Some(並)}fn
乜(&self,乛:&J)->F{let(七,仺)=(self.丂,self.丱);let 习=&self.s;let 丝=|乗:G|F::from(乗.count());let 丘=丝(乛.丒(七))-丝(习.丒(七));let 他=丝(习.丒(仺))-丝(乛.丒(仺));let 俰=丝(习.丄(仺))-丝(乛.丄(仺));let
侘=习.伲(仺)-乛.伲(仺);let 之=丝(习.之()&习.丒(仺))-丝(乛.之()&乛.丒(仺));12*丘+20*他+8*(俰-他).max(0)+5*侘+25*之}fn 傱(&self,丁:C)->F{let 一=self;let 乭=一.s.map().么.test(丁);if 乭&&一.s.久().來()&&!一.s.丒(一.丂).test(丁){20}else{0}}fn
偭(&self,丠:F)->M{let 一=self;一.s.丈(一.丱).iter().any(|丁|一.乓(丁,一.侖)<=丠)}fn 仁(&mut self){let 一=self;let mut 丈:K<(F,C)> =一.s.亍().iter().map(|丁|(一.乓(丁,一.与),丁)).collect();丈.sort_unstable();for(亳,丁)in
丈{if 一.s.丣().is_some(){return;}let Some((丌,丅))=一.s.仗(丁)else{continue;};let 丳=一.s.乊(一.丂,丅);let 乹=一.s.map().丏[一.丂][丁];let mut 丑:P<(F,C)> =None;for&丆 in 乹.iter().take_while(|&&丆|丆!=亼){let
丆=C::from(丆);if!丳.test(丆){continue;}let mut 乄=一.s.clone();if!乄.乖(俳(丌,丆)){continue;}let 中=if 一.伾(&乄){100000}else{一.乜(&乄)+10*(亳-一.乓(丆,一.与))+一.傱(丆)};if 丑.is_none_or(|(亩,_)|中>亩){丑=Some((中,丆));}}if
let Some((中,丆))=丑{if 中>0{一.乖(俳(丌,丆));}}}}fn 交(&mut self){let 一=self;if 一.s.丣().is_some(){return;}if 一.偭(儼){一.凫();}else{一.之();}}fn 凫(&mut self){let 一=self;if!一.s.久().伣()||一.s.下(一.丂)<人{return;}let
乹=一.s.map().丏[一.丂][一.侖];let 且:K<C> =乹.iter().take_while(|&&丁|丁!=亼).map(|&丁|C::from(丁)).collect();let 主=一.s.丒(一.丂);if 且.iter().any(|&丁|主.test(丁)&&一.s.书().test(丁)){return;}for
丁 in 且{let(x,y)=侰(丁);if 一.乖(L::亢{x,y}){return;}}}fn 之(&mut self){let 一=self;if!一.s.久().來(){return;}while 一.s.下(一.丂)>=人{let 丮=一.s.map().么&一.s.丒(一.丂)&一.s.丄(一.丂)&一.s.伆();let
Some(丁)=丮.iter().min_by_key(|&丁|(一.乓(丁,一.侖),丁))else{return;};let(x,y)=侰(丁);if!一.乖(L::付{x,y}){return;}}}fn 仇(&mut self){let 一=self;let 傦=if 一.丕<=3{0}else{5};for
_ in 0..儈{if 一.s.丣().is_some(){return;}let 下=一.s.下(一.丂);if 下<10{return;}let 冔=一.偭(僻);let 丼=一.s.仳(一.丂);let mut 丑:P<(F,L)> =None;let mut 倂:P<(F,L)> =None;let
mut 偒=G::T;for 丅 in 1..=一.s.久().什(){let 丳=一.s.乊(一.丂,丅);let 仄=(丼&丳).世(偒);偒=丳;let 件=10*F::from(丅);if 件>下{continue;}for 丁 in 仄.iter(){let 丗=僄(丅,丁);let mut
乄=一.s.clone();if!乄.乖(丗){continue;}let 乱=乄.下(一.丂);let 丢=乄.丢(一.丂);let 侘=一.s.伲(一.丱)-乄.伲(一.丱);let 兓=if 侘>0&&冔{乱+丢>=0}else{丢>=0&&(乱>=傦||侘>0)};if!兓{continue;}let
乜=一.乜(&乄);let 中=乜+一.傱(丁)-6*一.乓(丁,一.与)-10*(F::from(丅)-1);if 乜>0{if 丑.is_none_or(|(亩,_)|中>亩){丑=Some((中,丗));}}else if 丢>=3&&乱>=傦+10&&丅==1{if 倂.is_none_or(|(亩,_)|中>亩){倂=Some((中,丗));}}}}let
Some((_,丗))=丑.or(倂)else{return;};if!一.乖(丗){return;}}}}fn 册(l:&J,万:&mut Vec<L>){万.clear();冺(l,万);}const 亂:F=F::MAX;const 儇:C=8;struct 伛{不:[F;Q],习:[I;Q],}fn
佒(l:&J,丂:C,仁:M,与:C)->F{偤(l,丂,亶(l,丂,仁),与)}fn 偤(l:&J,丂:C,亶:G,与:C)->F{let mut 不=亂;侑(l,丂,亶,|丞,new|{if new.test(与){不=10*丞 as F;}不!=亂});不}fn 健(l:&J,丂:C,亶:G,与:C,丠:F,)->F{let
mut 不=亂;侑(l,丂,亶,|丞,new|{if 10*丞 as F>丠{return true;}if new.test(与){不=10*丞 as F;}不!=亂});不}fn 凂(l:&J,丂:C,亶:G,乂:F,与:C,丠:F,)->(G,F){let mut 乐=G::T;let mut
不=亂;侑(l,丂,亶,|丞,new|{let 个=10*丞 as F;if 个>乂&&(个>丠||不!=亂){return true;}if 个<=乂{乐|=new;}if 个<=丠&&不==亂&&new.test(与){不=个;}不!=亂&&个+10>乂});(乐.世(l.丄(丂)),不)}fn
八(l:&J,丂:C,仁:M,与:C,丠:F,)->F{健(l,丂,亶(l,丂,仁),与,丠)}fn 凃(l:&J,丂:C,亶:G,乂:F)->G{let mut 乐=G::T;侑(l,丂,亶,|丞,new|{if 10*丞 as F>乂{return true;}乐|=new;false});乐.世(l.丄(丂))}fn
亶(l:&J,丂:C,仁:M)->G{if 仁&&丂==l.両(){l.亍()}else{G::T}}fn 侑(l:&J,丂:C,亶:G,mut 众:impl FnMut(C,G)->M,){let 亵=l.久().什();let mut 佘=[G::T;3];let mut 乊=[G::T;3];let
mut 乑=G::T;for 丅 in 1..=亵{let 乗=l.乊(丂,丅);乊[C::from(丅)-1]=乗;佘[C::from(丅)-1]=乗.世(乑);乑|=乗;}let mut 丫=[l.丄(丂),G::T,G::T,G::T];let 冩=亶&l.丈(丂);for 丅 in 1..=亵{let
処=冩&l.似(丅);丫[0]|=処.丏()&乊[C::from(丅)-1];}let mut 亅=G::T;for 丞 in 0..{let new=丫[丞%4].世(亅);丫[丞%4]=G::T;if 众(丞,new){return;}亅|=new;let 丆=new.丏().世(亅);for(伢,且)in
佘.iter().enumerate(){丫[(丞+伢+1)%4]|=丆&*且;}if 丫.iter().all(|乗|乗.世(亅).is_empty()){break;}}}impl 伛{fn new(l:&J,丂:C,仁:M)->伛{let 亵=C::from(l.久().什());let mut
丳=[G::T;3];for(丐,乗)in 丳.iter_mut().enumerate().take(亵){*乗=l.乊(丂,丐 as I+1);}let 丄=l.丄(丂);let 丏=&l.map().丏[0];let mut 不=[亂;Q];let mut 习=[亼;Q];let mut 丫=[0u8;Q];let
mut 丝=0;let mut 催=G::T;for 丁 in 丄.iter(){不[丁]=0;丫[丝]=丁 as I;丝+=1;}if 仁&&丂==l.両(){for 上 in l.亍().iter(){let Some(丅)=l.佱(上)else{continue;};let 义=G::丁(上).丏()&丳[C::from(丅)-1];for
丁 in 义.iter(){if 不[丁]!=0{不[丁]=0;丫[丝]=丁 as I;丝+=1;}}}}while 丝>0{let mut 丑=0;for 丐 in 1..丝{let(a,b)=(C::from(丫[丐]),C::from(丫[丑]));if(不[a],a)<(不[b],b){丑=丐;}}let
丁=C::from(丫[丑]);丝-=1;丫[丑]=丫[丝];催.set(丁);for&丆 in&丏[丁]{if 丆==亼{break;}let 丆=C::from(丆);if 催.test(丆)||丄.test(丆){continue;}let Some(丅)=丳[..亵].iter().position(|乗|乗.test(丆))else{continue;};let
僂=不[丁]+10*(丅 as F+1);if 僂<不[丆]{if 不[丆]==亂{丫[丝]=丆 as I;丝+=1;}不[丆]=僂;习[丆]=丁 as I;}}}伛{不,习}}fn path(&self,与:C)->K<C>{let mut path=K::new();if 与>=Q||self.不[与]==亂{return
path;}let mut 丁=与;while self.习[丁]!=亼{path.push(丁);丁=C::from(self.习[丁]);}path.reverse();path}}struct 佹{三:K<L>,不:F,}fn 冢(l:&J,丂:C,丁:C)->P<I>{(1..=l.久().什()).find(|&丅|l.乊(丂,丅).test(丁))}fn
准(专:&mut J,七:C,丟:C,乂:F,三:&mut Vec<L>,亸:&mut i64,)->M{loop{if 专.丣()==Some(井::亽(七)){return true;}if 专.丒(七).test(丟)&&专.丄(七).test(丟){return true;}let 串=伛::new(专,七,false);let
不=串.不[丟];if 不==亂||*亸+不>乂{return false;}let Some(&丁)=串.path(丟).first()else{return false;};let Some(丅)=冢(专,七,丁)else{return false;};let 丗=L::乏{丅,x:(丁%Y)as
I,y:(丁/Y)as I,};if!专.乖(丗){return false;}*亸+=10*F::from(丅);三.push(丗);}}fn 偏(l:&J,七:C,亥:&[C],乂:F)->P<佹>{let mut 专=l.clone();let mut 三=K::new();let mut 亸=0;for&丟
in 亥{if!准(&mut 专,七,丟,乂,&mut 三,&mut 亸){return None;}}(亸<=乂).then_some(佹{三,不:亸,})}fn 凭(l:&J,七:C,与:C)->F{let 丵=l.map().valid;let 丒=l.丒(七)&丵;let 偝=|mut 乀:G|loop{let
丆=乀|(乀.丏()&丒);if 丆==乀{return 乀;}乀=丆;};let mut 乀=偝(l.丄(七));let mut 义=0;while!乀.test(与){let new=乀.丏().世(乀)&丵;if new.is_empty(){return F::MAX/20;}乀=偝(乀|new);义+=1;}义}fn
俗(l:&J,与:C,乂:F)->P<佹>{if 乂<0||l.丣().is_some()||与>=Q||l.map().乿.test(与){return None;}let 七=l.両();if l.丒(七).test(与)&&l.丄(七).test(与){return Some(佹{三:K::new(),不:0,});}if
10*凭(l,七,与)>乂{return None;}let mut 丑=偏(l,七,&[与],乂);let 亜=伛::new(l,七,false);let mut 书:K<C> =(l.书()&l.丒(1-七)).iter().filter(|&乷|乷!=与&&亜.不[乷]!=亂).collect();书.sort_by_key(|&乷|(l.map().丛(乷,与),乷));书.truncate(儇);for
乷 in 书{if let Some(並)=偏(l,七,&[乷,与],乂){if 丑.as_ref().is_none_or(|亩|並.不<亩.不){丑=Some(並);}}}丑}const 儆:C=20000;struct 佻{三:K<L>,不:F,且:F,丈:F,交:F,丢:F,丨:F,}struct
侾{且:F,丈:F,交:F,}fn 偼(l:&J,丂:C)->侾{let 丄=l.丄(丂);let 丈=l.丈(丂)&丄;let 中=倌(l,丈);侾{且:F::from(丄.count()),丈:中,交:F::from(((l.之()|l.书())&丄).count()),}}struct 债{七:C,佀:G,习:侾,丢:F,伱:C,乂:F,伴:C,path:K<L>,乢:K<佻>,index:HashMap<佅,C,BuildHasherDefault<DefaultHasher>>,}type
佅=[丩;3];fn 凹(mut 乫:佅,丁:C)->佅{乫[丁/64]|=1<<(丁%64);乫}impl 债{fn 偨(&mut self,专:&J,二:P<C>,他:佅,不:F,)->M{let 一=self;let 七=一.七;let 仄=match 二{None=>专.仳(七),Some(丁)=>G::丁(丁).丏(),}&一.佀;let
仄=仄.世(专.丒(七));let mut 丳=[G::T;3];for 丅 in 1..=专.久().什(){丳[C::from(丅)-1]=专.乊(七,丅);}for 丁 in 仄.iter(){let 亵=C::from(专.久().什());let Some(丐)=丳[..亵].iter().position(|乗|乗.test(丁))else{continue;};let
丅=丐 as I+1;let 件=10*F::from(丅);if 不+件>一.乂{continue;}if 一.伴>=儆{return false;}一.伴+=1;let mut 丆=专.clone();let 丗=L::乏{丅,x:(丁%Y)as I,y:(丁/Y)as I,};if!丆.乖(丗){continue;}一.path.push(丗);let
伸=凹(他,丁);一.凄(&丆,伸,不+件);let 共=一.path.len()<一.伱&&丆.丣().is_none();let 冊=!共||一.偨(&丆,Some(丁),伸,不+件);一.path.pop();if!冊{return false;}}true}fn 凄(&mut self,乛:&J,伸:佅,不:F){let
一=self;let 佢=1-一.七;let 于=偼(乛,佢);let 且=一.习.且-于.且;let 丈=一.习.丈-于.丈;if 且<=0&&丈<=0{return;}let 交=一.习.交-于.交;let 丢=乛.丢(一.七)-一.丢;let 函=乛.丣()==Some(井::亽(一.七));let
丨=if 函{F::MAX/2}else{3*且+丈+10*交+2*丢-不};if let Some(&个)=一.index.get(&伸){if 不>=一.乢[个].不{return;}}let 丷=佻{三:一.path.clone(),不,且,丈,交,丢,丨,};match 一.index.get(&伸){Some(&个)=>一.乢[个]=丷,None=>{一.index.insert(伸,一.乢.len());一.乢.push(丷);}}}}fn
偦(l:&J,伱:C,乂:F,丠:C)->K<佻>{乆(l,伱,乂,丠).0}fn 乆(l:&J,伱:C,乂:F,丠:C)->(K<佻>,C){if l.丣().is_some()||伱==0||丠==0{return(K::new(),0);}let 七=l.両();let 佢=1-七;let mut
俽=债{七,佀:l.丒(佢)|l.丒(佢).丏(),习:偼(l,佢),丢:l.丢(七),伱,乂,伴:0,path:K::new(),乢:K::new(),index:HashMap::default(),};俽.偨(l,None,[0;3],0);let 伴=俽.伴;let mut 乢=俽.乢;乢.sort_by(|a,b|b.丨.cmp(&a.丨).then(a.不.cmp(&b.不)));乢.truncate(丠);(乢,伴)}const
传:F=1000000;const 俀:F=200;fn 俾(l:&J,丂:C)->[F;5]{let 丄=l.丄(丂);let 丈=倌(l,l.丈(丂)&丄);[l.下(丂),3*l.丢(丂),4*F::from(丄.count()),丈,10*F::from((l.书()&丄).count()),]}fn
倌(l:&J,且:G)->F{(1..=3u8).map(|丅|{10*F::from(丅)*F::from((且&l.似(丅)).count())}).sum()}fn 乇(l:&J,丂:C)->F{俾(l,丂).iter().sum()}fn 傉(l:&J,丂:C,乼:G)->F{let 丠=l.下(丂)+l.丢(丂)+俀;偲(l,丂,健(l,丂,乼,U[1-丂],丠),)}fn
傈(l:&J,丂:C,乼:G)->(F,G){let 乂=l.下(丂)+l.丢(丂);let(串,不)=凂(l,丂,乼,乂,U[1-丂],乂+俀,);(偲(l,丂,不),串)}fn 偲(l:&J,丂:C,不:F)->F{if 不==亂{return F::MIN;}l.下(丂)+l.丢(丂)-不}fn
価(亴:F)->F{亴.clamp(-俀,0)}fn 兿(l:&J,丂:C,乼:[G;2],)->(F,[F;2]){let 丧=1-丂;偮(l,丂,||{[傉(l,丂,乼[0]),傉(l,丧,乼[1]),]})}fn 偮(l:&J,丂:C,仑:impl FnOnce()->[F;2],)->(F,[F;2]){let
丧=1-丂;match l.丣(){Some(井::亽(凸))=>{return(if 凸==丂{传}else{-传},[0,0])}Some(井::倞)=>return(0,[0,0]),None=>{}}let mut 丨=乇(l,丂)-乇(l,丧);if 丂==l.両(){let mut 丆=l.clone();丆.伨();if
丆.丣().is_none()&&八(&丆,丧,true,U[丂],丆.下(丧))!=亂{丨-=传/2;}}let 仑=仑();(丨+価(仑[0])-価(仑[1]),仑)}
