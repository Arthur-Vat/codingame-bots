// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type C=usize;type I=u8;type 佶=u16;type O=u32;type 个=u64;type 佂=u128;type 併=i32;type F=i64;type 亀=f64;type M=bool;type 九=String;type 乯=Instant;type K<T>=Vec<T>;type
P<T>=Option<T>;use std::cell::RefCell;use std::collections::{BTreeMap,BTreeSet,HashMap};use std::collections::hash_map::DefaultHasher;use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::{Arc,OnceLock};use std::time::{Duration,Instant};const
價:M=true;fn 冒(l:&J,丁:C,佭:F,串:G,並:F)->M{let 七=l.両();let 丱=1-七;let 傀=價&&並<=l.下(丱)+2*l.丢(丱).max(0);let 佁=G::丁(丁)|G::丁(丁).丏();if!傀&&(佁&串).is_empty(){return
false;}let(x,y)=乮(丁);let mut 乛=l.clone();if!乛.乖(L::亢{x,y}){return false;}if 佬(&乛,七)<佭{return true;}傀&&体(&乛,丱,false,U[七])>並}const 児:M=false;const 儙:I=2;const
倻:I=1;const 倡:I=2;const 侂:C=0;const 係:C=2;const 儢:M=false;const 儤:M=false;const 儣:M=false;const 儡:M=false;const 儅:C=4;const 倛:C=5;#[derive(Clone)]enum
丰{仩(L),亻(K<L>),}impl 丰{fn 三(&self)->&[L]{match self{丰::仩(丗)=>std::slice::from_ref(丗),丰::亻(三)=>三,}}}fn 乮(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 偸(l:&J,万:&mut
Vec<丰>){万.clear();if l.丣().is_some(){return;}let 七=l.両();let 亵=l.乆().什();let mut 丳=[G::T;4];for 丅 in 1..=亵{丳[C::from(丅)]=l.之(七,丅);}for 上 in l.亍().iter(){let
Some((丌,丅))=l.仗(上)else{continue;};let 乊=G::丁(上).丏()&丳[C::from(丅)];for 两 in 乊.iter(){let(x,y)=乮(两);万.push(丰::仩(L::五{丌,x,y}));}}let 下=l.下(七);let 丄=l.丄(七);let
丼=l.仴(七);let 亓=match 儙{0=>丼,1=>{let 佑=l.map().valid.世(丄).丏()&丄;丼.世(丄)|佑}_=>丼.世(丄),};for 丅 in 1..=亵{let 不=10*F::from(丅);if 下<不{break;}let mut 且=亓&丳[C::from(丅)];for
冥 in 1..丅{且=且.世(丳[C::from(冥)]);}for 丁 in 且.iter(){let(x,y)=乮(丁);万.push(丰::仩(L::乐{丅,x,y}));}}if 下>=人{let 丮=l.丒(七)&丼&l.伇();if l.乆().侇(){for 丁 in(丮&l.map().义).iter(){let(x,y)=乮(丁);万.push(丰::仩(L::付{x,y}));}}if
l.乆().伤(){let 佑=l.map().valid.世(l.丒(七)).丏();let 且=(丮&佑).世(l.map().义);let 串=串(l,1-七);let 佭=F::from((串&l.丄(七)).count());let 並=体(l,1-七,false,U[七]);let 丬=if
児{let(从,侖)=乘(l,七);从.世(侖)}else{G::T};for 丁 in 且.iter().filter(|&丁|{let 佁=G::丁(丁)|G::丁(丁).丏();!(佁&丬).is_empty()||冒(l,丁,佭,串,並)}){let(x,y)=乮(丁);万.push(丰::仩(L::亢{x,y}));}}}let
冑=match 倻{1=>人,2=>10,_=>F::MAX,};if 下>=冑{let 串=串(l,1-七);let 仃=l.map().valid.世(l.丒(七)|l.丒(1-七));for 上 in(l.亍()&串).iter(){let Some((丌,丅))=l.仗(上)else{continue;};let
乊=G::丁(上).丏()&丳[C::from(丅)]&仃;let(伋,伌)=乮(上);let 仐=if 倻==1{if l.map().义.test(上){continue;}L::亢{x:伋,y:伌}}else{L::乐{丅:1,x:伋,y:伌,}};for 两 in 乊.iter(){let(x,y)=乮(两);万.push(丰::亻(vec![L::五{丌,x,y},仐]));}}}if
倡!=0&&下>=人&&l.乆().伤(){円(l,&丳,万);}if 侂!=0&&下>=20{减(l,丳[1],下,万);}if 儡{兵(l,丳[1],下,万);}for 丷 in 偨(l,倛,下,儅){if 丷.三.len()>1{万.push(丰::亻(丷.三));}}if let Some(並)=俗(l,U[1-七],下){if
並.三.len()>1{万.push(丰::亻(並.三));}}}fn 円(l:&J,丳:&[G;4],万:&mut Vec<丰>){let 七=l.両();let 丱=1-七;let 串=串(l,丱);let 严=l.丒(七);let 业=l.丒(丱);let 佑=业.丏();let 义=l.map().义;for
上 in(l.亍()&串&l.丄(七)).iter(){if 义.test(上){continue;}let Some((丌,丅))=l.仗(上)else{continue;};let 兛=l.map().丛(上,U[丱]);let 乊=G::丁(上).丏()&丳[C::from(丅)];let(伋,伌)=乮(上);for
两 in 乊.iter(){let 俍=match 倡{1=>严.test(两)&&l.map().丛(两,U[丱])>兛,2=>严.test(两)&&佑.test(两),_=>严.test(两)||(业.test(两)&&两!=U[丱]),};if!俍{continue;}let(x,y)=乮(两);万.push(丰::亻(vec![L::五{丌,x,y},L::亢{x:伋,y:伌},]));}}}fn
减(l:&J,修:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 仃=丯.valid.世(l.丒(七)|l.丒(1-七));let 丬=仃&修;let 亓:K<C> =(l.丄(七).丏()&丬).iter().collect();if 亓.is_empty(){return;}let
俵=|与:C|{亓.iter().copied().min_by_key(|&丁|(丯.丛(丁,与),丁))};let mut 俘:K<(C,C)> =K::new();if 儢{for 丟 in 凐(l,&亓){if let Some(乎)=俵(丟){俘.push((乎,丟));}}}else{let
与=U[1-七];let mut 倄=亓.clone();倄.sort_by_key(|&丁|(丯.丛(丁,与),丁));倄.truncate(係);俘.extend(倄.into_iter().map(|乎|(乎,与)));}let 仒=C::try_from(下/10).unwrap_or(0).min(侂);for(乎,与)in
俘{let mut 並=vec![乎];let mut 他=G::丁(乎);while 並.len()<仒{let 二=並[並.len()-1];if 二==与{break;}let 丆=(G::丁(二).丏()&丬).世(他).iter().min_by_key(|&丁|(丯.丛(丁,与),丁));let
Some(丆)=丆 else{break;};並.push(丆);他.set(丆);let 三=並.iter().map(|&丁|{let(x,y)=乮(丁);L::乐{丅:1,x,y}}).collect();万.push(丰::亻(三));}if 儣{冡(l,&並,万);}}}fn 冡(l:&J,並:&[C],万:&mut
Vec<丰>){let 七=l.両();let 乎=並[0];let 乼=l.亍()&l.丈(七)&G::丁(乎).丏();for 上 in 乼.iter(){let Some((丌,丅))=l.仗(上)else{continue;};if!l.之(七,丅).test(乎){continue;}let(x,y)=乮(乎);let
mut 三=vec![L::五{丌,x,y}];for&丁 in&並[1..]{let(x,y)=乮(丁);三.push(L::乐{丅:1,x,y});万.push(丰::亻(三.clone()));}}}fn 凐(l:&J,亓:&[C])->K<C>{let 七=l.両();let 丯=l.map();let(丿,丶)=侕(l);let
严:K<C> =l.丈(七).iter().collect();let 业:K<C> =l.丈(1-七).iter().collect();let 侔=|丟:C|{亓.iter().map(|&丁|丯.丛(丁,丟)).min().unwrap_or(I::MAX)};let 兪=|丟:C|{let 串=侔(丟);严.iter().any(|&令|{let
d=丯.丛(令,丟);d<=串&&业.iter().all(|&丱|d<丯.丛(丱,丟))})};let 俰=|丟:C|{儤&&(l.丒(1-七).test(丟)||业.iter().any(|&丱|丯.丛(丱,丟)<侔(丟)))};let 丬=|且:G|->K<C>{let mut 亥:K<C> =且.世(l.丒(七)).iter().filter(|&丟|侔(丟)!=I::MAX&&!兪(丟)&&!俰(丟)).collect();亥.sort_by_key(|&丟|(侔(丟),丟));亥};let
mut 亥=丬(丶);if 亥.is_empty(){亥=丬(丿);}亥.truncate(係);亥}fn 六(l:&J)->K<C>{let 七=l.両();let 丯=l.map();let(丿,丶)=侕(l);let 丄=l.丄(七);let 严=l.丒(七);let 串=串(l,1-七);let
业:K<C> =l.丈(1-七).iter().collect();let 偵=|丁:C|{丄.iter().map(|a|丯.丛(a,丁)).min().unwrap_or(I::MAX)};let mut 且:K<C> =(丿|丶).iter().filter(|&丁|{if 严.test(丁){丄.test(丁)&&串.test(丁)}else{!l.丒(1-七).test(丁)&&业.iter().any(|&e|丯.丛(e,丁)<偵(丁))}}).collect();且.sort_by_key(|&丁|(I::from(!丶.test(丁)),偵(丁),丁));且.truncate(
2*係);且}fn 兵(l:&J,修:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 仃=丯.valid.世(l.丒(七)|l.丒(1-七));let 丬=仃&修;let 丄=l.丄(七);let 丮=丄&l.伇();let 冤=if 侂==0{3}else{侂};for
丁 in 六(l){if!l.丒(七).test(丁){let 乎=(丄.丏()&丬).iter().min_by_key(|&c|(丯.丛(c,丁),c));if let Some(乎)=乎{let mut 並=vec![乎];let mut 他=G::丁(乎);while 並[並.len()-1]!=丁&&並.len()<冤{let
二=並[並.len()-1];let 丆=(G::丁(二).丏()&丬).世(他).iter().min_by_key(|&c|(丯.丛(c,丁),c));let Some(丆)=丆 else{break;};並.push(丆);他.set(丆);}let 不=10*F::try_from(並.len()).unwrap_or(F::MAX);if
並.len()>=2&&並[並.len()-1]==丁&&不<=下{let 三=並.iter().map(|&c|{let(x,y)=乮(c);L::乐{丅:1,x,y}}).collect();万.push(丰::亻(三));}}}if 下>=人&&l.乆().伤(){let 义=(G::丁(丁)|G::丁(丁).丏())&丮;for
乷 in 义.世(丯.义).iter(){let(x,y)=乮(乷);万.push(丰::仩(L::亢{x,y}));}}}}const 倱:I=2;const 兀:F=5;fn 乼(l:&J,丂:C)->G{俴(l,丂,倱)}fn 俴(l:&J,丂:C,上:I)->G{let mut 乼=G::T;if
上>3{return 乼;}for 丅 in 上.max(1)..=3{乼|=l.伽(丅);}乼&l.丈(丂)&l.丄(丂)}fn 串(l:&J,么:C)->G{let 乂=l.下(么)+l.丢(么);凈(l,么,乼(l,么),乂)}fn 仍(l:&J,丂:C)->G{串(l,1-丂)&l.丄(丂)}fn
佬(l:&J,丂:C)->F{F::from(仍(l,丂).count())}const 倰:F=4;fn 冪(且:F)->F{且/倰}fn 乌(l:&J,丂:C,仍:G)->F{let 丄=l.丄(丂);let 乌=(l.乌()&丄).世(仍);let 且=F::from(丄.count());let
俒=if l.乙()<=僥{且/僤+僣}else{冪(且)};俒*F::from(乌.count())}const 僥:O=15;const 僣:F=6;const 僤:F=倰;const 儫:F=2;const 侃:I=1;const 债:I=3;const 儬:I=6;fn 军(仲:I,丼:I,伉:I,d:I)->I{match
仲{0=>4,1 if d<=丼=>4,1=>0,_ if d<=丼=>4,_ if d>=伉=>0,_=>(4*O::from(伉-d)/O::from(伉-丼))as I,}}fn 僓(l:&J,丂:C)->F{let 丄=l.丄(丂);let 丱=if 侃==0{G::T}else{l.丄(1-丂)};let[a,b,c]=丄.佳();let[e,f,g]=丱.佳();let
mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^丂 as 个).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let
丐=(hash as C)&(偉-1);兑.with(|俔|{let mut 俔=俔.borrow_mut();let 仺=&mut 俔[丐];if 仺.0==丄&&仺.1==丱&&仺.2==丂 as I+1{return 仺.3;}let 丨=if 侃==0{击(丄,U[丂])}else if 侃==1{let
丵=l.map().valid;let mut 丼=丱&丵;for _ in 0..债{丼=(丼|丼.丏())&丵;}出(丄,U[丂],丼)}else{let d=为(l,丱);let mut 乧=[0u8;Q];for(w,&乊)in 乧.iter_mut().zip(d.iter()){*w=军(侃,债,儬,乊);}僔(丄,U[丂],&乧)};*仺=(丄,丱,丂
as I+1,丨);丨})}const 偉:C=1<<15;thread_local!{static 兑:std::cell::RefCell<K<(G,G,I,F)>> =std::cell::RefCell::new(vec![(G::T,G::T,0,0);偉]);}fn 凂(丄:G)->G{let
n=丄.侦();let s=丄.侧();let e=丄.傱();let w=丄.傲();let 冯=e.侦();let 冰=w.侦();let 凓=e.侧();let 凣=w.侧();let 冚=[n&冯&e,e&凓&s,s&凣&w,w&冰&n];let 仧=|a:G,b:G|(a|b).世(a&b);let
偋=|[a,b,c,d]:[G;4]|{let(傫,偘)=(仧(a,b),a&b);let(催,做)=(仧(c,d),c&d);let t=傫&催;let 偙=仧(偘,做);(仧(傫,催),仧(偙,t),(偘&做)|(t&偙))};let(冔,偼,冕)=偋([n,e,s,w]);let(兺,偬,养)=偋(冚);let
偒=兺.世(冔);let 僖=仧(偼,偬);let 兯=仧(僖,偒);let 兜=偬.世(偼)|偒.世(僖);let 兰=仧(仧(冕,养),兜);丄&(兯|兰)}fn 出(丄:G,乵:C,丼:G)->F{if!丄.test(乵){return 0;}let 乶=丄.count();let mut 买=0i64;let
mut 仒=0i64;for v in(凂(丄)&丼).iter(){if v==乵{continue;}let 乲=丄.世(G::丁(v));let mut 予=G::丁(乵);loop{let 丆=(予|予.丏())&乲;if 丆==予{break;}予=丆;}let 丷=F::from(乶-1-予.count());if
丷>0{买+=4;仒=仒.max(4*丷);}}(买+仒)/4}fn 击(丄:G,乵:C)->F{僔(丄,乵,&[4;Q])}fn 僔(丄:G,乵:C,乧:&[I;Q])->F{struct 佃<'a>{乧:&'a[I;Q],丄:G,亘:[I;Q],乴:[I;Q],size:[I;Q],仼:I,买:F,仒:F,}fn
优(d:&mut 佃<'_>,v:C)->I{d.仼+=1;let 亘=d.仼;d.亘[v]=亘;let mut 乴=亘;let mut 俿=1u8;let mut 丷=0u8;for w in(G::丁(v).丏()&d.丄).iter(){if d.亘[w]==0{let 僀=优(d,w);俿+=僀;乴=乴.min(d.乴[w]);if
d.乴[w]>=亘{丷+=僀;}}else{乴=乴.min(d.亘[w]);}}d.乴[v]=乴;d.size[v]=俿;if 丷>0&&d.亘[v]>1{let w=F::from(d.乧[v]);d.买+=w;d.仒=d.仒.max(w*F::from(丷));}俿}if!丄.test(乵){return
0;}let mut d=佃{乧,丄,亘:[0;Q],乴:[0;Q],size:[0;Q],仼:0,买:0,仒:0,};优(&mut d,乵);(d.买+d.仒)/4}fn 凕(l:&J,丂:C)->F{儫*(僓(l,1-丂)-僓(l,丂))}fn 偩(l:&J,丂:C)->F{if l.下(丂)+l.丢(丂)>=0{return
0;}倌(l,l.丈(丂)&l.丄(丂))}const 億:F=15;const 兊:[F;2]=[3,1];const 先:[F;2]=[4,20];fn 凡(l:&J,丂:C)->[F;2]{let 丈=l.丈(丂)&l.丄(丂);[2,3].map(|丅|F::from((丈&l.伽(丅)).count()))}fn
傿(l:&J,丂:C)->F{let[僊,凬]=凡(l,丂);let 偓=|丅:C|(3-兊[丅])*先[丅];-億*僊+偓(0)*僊+偓(1)*凬}const 僸:F=0;const 僻:F=2;const 僺:F=100;fn 債(亴:F)->F{if 亴<0{return 0;}僸+僻*亴.min(僺)/2}const
便:I=2;const 倭:F=2;const 倬:F=4;const 僽:I=3;fn 仟(l:&J,丂:C)->F{if 倭==0{return 0;}let 丵=l.map().valid;let mut 丈=G::T;for 丅 in 1..=僽.min(3){丈|=l.伽(丅);}let 丈=丈&l.丈(丂)&l.丄(丂);let
mut 以=丵.世(l.丒(丂));let mut 亯=G::T;let mut 乊=0;for 丛 in 1..=倬{以=(以|以.丏())&丵;let 亳=(丈&以).世(亯);乊+=(丛-1)*F::from(亳.count());亯|=亳;}乊+=倬*F::from(丈.世(亯).count());倭*乊}const
儵:F=2;const 儲:O=9;const 儱:F=3;const 儳:M=false;const 儴:F=0;fn 侩(l:&J,丂:C)->F{凢(l,丂,(儵,儲,儱,儳,儴),)}fn 凢(l:&J,丂:C,(丞,上,亮,仐,傛):(F,O,F,M,F),)->F{if 丞==0||l.乙()<上{return
0;}let 丵=l.map().valid;let mut 丈=l.丈(丂)&l.丄(丂)&l.伽(1);if 仐{let mut 丼=l.丈(1-丂);for _ in 0..2{丼=(丼|丼.丏())&丵;}丈=丈.世(丼);}if 丈==G::T{return 0;}let 僃=l.之(丂,1).世(l.丒(丂));let
凍=l.丒(丂)|僃;let mut 以=僃;let mut 亯=G::T;let mut 乊=0;let mut 傜=0;for 丛 in 1..亮{以=(以|以.丏())&凍;let 亳=(丈&以).世(亯);乊+=(丛-1)*F::from(亳.count());if 丛==1&&傛!=0&&丂==l.両(){傜=F::from((亳&l.亍()).count());}亯|=亳;}乊+=(亮-1)*F::from(丈.世(亯).count());丞*乊+傛*傜}const
偈:F=8;fn 乘(l:&J,丂:C)->(G,G){let 丄=l.丄(丂);let 从=丄&l.丒(1-丂).丏();let 书=l.书()&丄;(从,从&(书|书.丏()))}fn 僐(l:&J,丂:C)->F{if 偈==0{return 0;}偈*F::from(乘(l,丂).1 .count())}const
侻:F=0;const 倩:I=1;const 倪:F=4;const 侼:F=0;const 倨:F=0;const 僯:O=14;const 僮:F=2;const 假:F=0;const 兏:O=14;fn 伙(l:&J,丂:C)->F{if 假==0||l.乙()>兏{return 0;}let
严=为(l,l.丄(丂));let 业=为(l,l.丄(1-丂));let mut 仂=0;for c in l.map().valid.iter(){match 严[c].cmp(&业[c]){std::cmp::Ordering::Less=>仂+=1,std::cmp::Ordering::Greater=>仂-=1,std::cmp::Ordering::Equal=>{}}}假*仂}struct
倫{valid:G,丿:G,丶:G,}thread_local!{static 僰:std::cell::RefCell<P<倫>> =const{std::cell::RefCell::new(None)};}fn 侕(l:&J)->(G,G){僰.with(|丁|{let mut 乓=丁.borrow_mut();let
丵=l.map().valid;if 乓.as_ref().is_none_or(|z|z.valid!=丵){let 伖=伖(l);let mut 丿=G::T;for c in 丵.iter(){if 伖[c]<=僮{丿.set(c);}}*乓=Some(倫{valid:丵,丿,丶:休(l),});}乓.as_ref().map_or((G::T,G::T),|z|(z.丿,z.丶))})}fn
侖(l:&J,丂:C)->G{let 丄=l.丄(丂);let 书=l.书()&丄;(书|书.丏())&丄}fn 丟(l:&J,丂:C)->F{if(侻==0&&倪==0&&侼==0&&倨==0)||l.乙()>僯{return 0;}let(丿,丶)=侕(l);let mut 乶=0;if 侻!=0{let
严=为(l,l.丄(丂));let 业=为(l,l.丄(1-丂));let mut 仂=0;for c in 丿.iter(){let(a,b)=(严[c],业[c]);if a!=I::MAX&&a.saturating_add(倩)<=b{仂+=1;}else if b!=I::MAX&&b.saturating_add(倩)<=a{仂-=1;}}乶+=侻*仂;}let
丝=|乗:G|F::from(乗.count());let(主,业)=(l.丄(丂),l.丄(1-丂));乶+=倪*(丝(主&丿)-丝(业&丿));if 侼!=0{乶+=侼*(丝(侖(l,丂)&丿)-丝(侖(l,1-丂)&丿));}乶+=倨*(丝(主&丶)-丝(业&丶));乶}const 値:F=4;const
倣:F=0;const 僪:F=4;const 僫:O=12;fn 冊()->[G;2]{static 僩:std::sync::OnceLock<[G;2]> =std::sync::OnceLock::new();*僩.get_or_init(冋)}fn 冋()->[G;2]{let mut 万=[G::T;2];for
c in 0..Q{let(x,y)=((c%Y)as F,(c/Y)as F);if x-y>=値{万[0].set(c);}else if y-x>=値{万[1].set(c);}}万}fn 僒(l:&J,丂:C)->F{let[a,b]=冊();let 丄=l.丄(丂);F::from((丄&a).count().min((丄&b).count())).min(僪)}fn
冉(l:&J,丂:C)->F{if 倣==0||l.乙()>僫{return 0;}倣*(僒(l,丂)-僒(l,1-丂))}const 偀:C=17;const 兒:[F;偀]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn
产(侫:F,伾:F)->F{if 伾==100{侫}else{侫*伾/100}}fn 冀(l:&J,丂:C)->F{冁(l,丂,&兒)}#[inline(always)]fn 冁(l:&J,丂:C,w:&[F;偀])->F{let 乼=[俴(l,丂,便),俴(l,1-丂,便),];let 偶=倱==便;let
mut 俺=[G::T;2];let(丩,仑)=if 偶{偰(l,丂,||{let(严,冹)=傊(l,丂,乼[0]);let(业,凪)=傊(l,1-丂,乼[1]);俺=[冹,凪];[严,业]})}else{冂(l,丂,乼)};let 傶=債(仑[0])-債(仑[1]);if l.丣().is_some(){return
丩+傶;}let mut 丩=丩+产(傶,w[6]);if w[..6].iter().any(|&x|x!=100){let 严=俾(l,丂);let 业=俾(l,1-丂);for i in 0..5{let 伒=严[i]-业[i];丩+=产(伒,w[i])-伒;}let 傢=侢(仑[0])-侢(仑[1]);丩+=产(傢,w[5])-傢;}let(严,业)=if
偶{(俺[1]&l.丄(丂),俺[0]&l.丄(1-丂),)}else{(仍(l,丂),仍(l,1-丂))};let 佭=F::from(业.count())-F::from(严.count());丩-侩(l,丂)+侩(l,1-丂)+产(-2*偩(l,丂)+2*偩(l,1-丂),w[7])+产(凕(l,丂),w[8])+产(傿(l,丂)-傿(l,1-丂),w[9],)+产(-仟(l,丂)+仟(l,1-丂),w[10])+产(兀*佭/4,w[11])+产(乌(l,丂,严)-乌(l,1-丂,业),w[12],)+产(僐(l,丂)-僐(l,1-丂),w[13])+产(丟(l,丂),w[14])+产(
伙(l,丂),w[15])+产(冉(l,丂),w[16])}struct 佊{侮:佋,丈:K<(O,C,[I;享])>,}impl 佊{fn new(l:&J)->佊{let 侮=佋::new(l);let 丈=l.亍().iter().filter_map(|丁|{let(丌,_)=l.仗(丁)?;let
乫=侮.key(l,丁)?;Some((丌,丁,伶(&乫)))}).collect();佊{侮,丈}}fn 傅(&self,l:&J,亃:&丰)->P<(乞,[I;享])>{let 丰::仩(L::五{丌,x,y})=亃 else{return None;};let&(_,上,p)=self.丈.iter().find(|u|u.0==*丌)?;let
两=C::from(*y)*Y+C::from(*x);Some((self.侮.kind(l,上,两),p))}fn 伶(&self,l:&J,亃:&丰)->I{self.傅(l,亃).map_or(0,|(乺,p)|p[乺 as C])}fn filter(&self,l:&J,k:C,也:&mut
Vec<丰>){也.retain(|亃|match self.傅(l,亃){Some((乺,p))=>{let 丽=冣(&p);丽.is_empty()||丽.iter().take(k).any(|&亩|亩==乺)}None=>true,});}}const 佸:C=1;const 儞:C=0;const
倠:F=20;const 借:F=60;const 倝:P<C> =None;const 僢:亀=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亚{传,佻,倥,}#[derive(Clone,Copy)]struct 侀{亨:O,些:C,仸:C,伎:亚,free:M,}const
儐:亀=1000.0;const 僬:佂=50;const 儂:亀=4000.0;const 儁:P<侀> =Some(侀{亨:100,些:2,仸:2,伎:亚::传,free:true,});const 儍:C=8*佸;const 儝:C=3*佸;const 儆:C=32*佸;const 償:个=300*佸
as 个;const 僡:亀=0.75;const 僵:P<O> =Some(7);const 僳:M=false;const 僲:F=10;const 僴:O=6;const 俆:P<C> =None;const 俇:M=false;const 兆:O=7;#[derive(Clone,Copy)]struct
乩{乬:P<乯>,乁:P<乯>,乡:P<乯>,亝:个,}#[derive(Default)]struct 侅{三:K<L>,保:C,仌:个,东:C,中:C,偞:C,亲:C,丩:P<F>,乕:M,傻:M,件:C,}const 兎:M=true;#[derive(Clone)]struct 亗{三:K<L>,何:F,}struct
仜{三:K<L>,end:J,first:P<个>,丘:P<K<亗>>,}type 会=HashMap<个,F,BuildHasherDefault<DefaultHasher>>;struct 伞{七:C,亏:M,limit:乩,仌:个,伭:会,仹:P<K<丰>>,侨:M,乣:P<伀>,伨:(C,C),}const
促:F=0;const 倕:M=true;const 僛:M=false;const 倔:P<I> =None;fn 兡(l:&J,东:&[亗],万:&mut Vec<丰>){if!倕&&倔.is_none(){return;}let 仸=东.iter().map(|乥|乥.三.as_slice());兢(l,仸,(倕,僛,倔),万,);}fn
兢<'a>(l:&J,仸:impl Iterator<Item=&'a[L]>,(书,丏,丅):(M,M,P<I>),万:&mut Vec<丰>,){let 七=l.両();let 主=l.丄(七);let mut 佘=G::T;for 乥 in 仸{for 丗 in 乥{if let L::乐{x,y,..}|L::五{x,y,..}=*丗{let
丁=C::from(y)*Y+C::from(x);if 主.test(丁){佘|=G::丁(丁);}}}}if 佘.is_empty(){return;}let 丮=l.伇()&主;let 下=l.下(七);let 傤=|丗:L,万:&mut Vec<丰>|{if!万.iter().any(|a|a.三()==[丗]){万.push(丰::仩(丗));}};if
书&&下>=人&&l.乆().伤(){let mut 且=佘;if 丏{且|=佘.丏();}for 丁 in(且&丮).世(l.map().义).iter(){let(x,y)=乮(丁);傤(L::亢{x,y},万);}}if let Some(丅)=丅.filter(|&丅|丅<=l.乆().什()){if
下>=10*F::from(丅){for 丁 in(佘&丮).iter(){let(x,y)=乮(丁);傤(L::乐{丅,x,y},万);}}}}fn 俏(l:&mut J,三:&[L])->M{三.iter().all(|&丗|l.乖(丗))}fn 乫(三:&[L])->个{let mut hash:个=0xcbf29ce484222325;for
丗 in 三{let(乺,a,b,c)=match*丗{L::五{丌,x,y}=>(1,个::from(丌),x,y),L::乐{丅,x,y}=>(2,个::from(丅),x,y),L::付{x,y}=>(3,0,x,y),L::亢{x,y}=>(4,0,x,y),};let 佀=乺|a<<8|个::from(b)<<40|个::from(c)<<48;hash=(hash^佀).wrapping_mul(0x0100000001b3);}hash}fn
來(久:&J,乥:&[L])->J{let mut 丆=久.clone();丆.伩();for&丗 in 乥{丆.乖(丗);}丆.伩();丆}fn 佟(l:&J)->P<K<L>>{let 七=l.両();let 与=U[1-七];let 伿=|乄:&J|乄.丣()==Some(井::亽(七));for
丁 in l.亍().iter(){if l.map().丛(丁,与)!=1{continue;}let Some((丌,_))=l.仗(丁)else{continue;};let(x,y)=乮(与);let 丗=L::五{丌,x,y};let mut 乄=l.clone();if 乄.乖(丗)&&伿(&乄){return
Some(vec![丗]);}}let 並=俗(l,与,l.下(七))?;let mut 乄=l.clone();(俏(&mut 乄,&並.三)&&伿(&乄)).then_some(並.三)}fn 傾(l:&J,丂:C,临:F)->M{let 不=偦(l,丂,l.丈(丂),U[1-丂]);不!=亂&&l.下(丂)+临*l.丢(丂)>=不}fn
傽(l:&J)->M{let 七=l.両();if 促==0||l.丣().is_some(){return false;}let mut 丆=l.clone();丆.伩();let 佬=丆.丣().is_none()&&体(&丆,1-七,true,U[七])<=丆.下(1-七);!佬&&傾(l,七,促)}fn
内(仦:F,丨:F,冸:F,傟:F,下:F)->F{if 傟==0||冸<下{return 仦;}仦-傟*(丨-仦).max(0)/100}impl 伞{fn 偕(&self,久:&J)->M{self.侨&&久.丣()!=Some(井::亽(self.七))&&!傾(久,self.七,促)}fn 亸(&self)->M{self.仌>=self.limit.亝||self.limit.乬.is_some_and(|t|乯::now()>=t)}fn
丩(&mut self,久:&J,东:&[亗],俓:F)->F{self.仌+=1;self.侣(久,东,俓)}fn 侣(&self,久:&J,东:&[亗],俓:F)->F{let 一=self;if 久.丣()==Some(井::亽(一.七)){return 伡;}if 东.is_empty(){return
一.value(久);}let mut 仦=F::MAX;for 乥 in 东{仦=仦.min(一.value(&來(久,&乥.三)));if 仦<=俓{break;}}if 倠>0&&久.下(1-一.七)>=借{let 丨=一.value(久);return 内(仦,丨,久.下(1-一.七),倠,借,);}仦}fn
value(&self,l:&J)->F{let 佐=冀(l,self.七);match&self.乣{Some(乣)if l.丣().is_none()=>佐+乣.侫(l,self.七),_=>佐,}}fn 互(&self,乵:&J,乀:&J)->P<佊>{let 冲=(俆.is_some()||俇)&&!self.亏&&乵.乙()>=兆;冲.then(||佊::new(乀))}fn
偌(&self,也:&mut Vec<丰>){if let Some(乣)=&self.乣{for 価 in&乣.件{也.push(丰::亻(価.clone()));}}}#[allow(clippy::too_many_arguments)]fn 冽(&mut self,乀:&J,伧:F,也:&[丰],丽:&[(F,C)],亅:&mut[M],东:&[亗],伪:&mut
会,俭:M,)->(P<(C,J,F)>,M){let mut 丑=None;let mut 侉=伧;for&(依,丐)in 丽{if 亅[丐]{continue;}if 俭&&依!=F::MAX&&依<=侉-伧{return(丑,true);}if self.亸(){return(丑,false);}亅[丐]=true;let
三=也[丐].三();let mut 丆=乀.clone();if!俏(&mut 丆,三)||self.偕(&丆){伪.insert(乫(三),F::MIN/4);continue;}let 丩=self.丩(&丆,东,侉);伪.insert(乫(三),丩-伧);if 丩>侉{侉=丩;丑=Some((丐,丆,丩));}}(丑,false)}fn
例(&mut self,乵:&J,东:&[亗],住:&[个],入:M)->仜{let 一=self;let mut 亜=None;let mut 乀=乵.clone();let mut 三=K::new();let mut 伧=一.丩(&乀,东,F::MIN);let mut 伪=会::default();let
mut 也=K::new();let mut 丽=K::new();while 乀.丣().is_none()&&!一.亸(){if 三.is_empty()&&入{match&一.仹{Some(仹)=>也.clone_from(仹),None=>{偸(&乀,&mut 也);if let Some(乣)=一.乣.as_ref().filter(|g|g.傕){也.push(丰::亻(乣.丙.clone()));}一.偌(&mut
也);一.仹=Some(也.clone());}}}else{偸(&乀,&mut 也);一.偌(&mut 也);}兡(&乀,东,&mut 也);let 互=一.互(乵,&乀);if let(Some(互),Some(k))=(&互,俆){互.filter(&乀,k,&mut 也);}丽.clear();for(丐,亃)in
也.iter().enumerate(){let k=乫(亃.三());let 依=伪.get(&k).or(一.伭.get(&k)).copied();丽.push((依.unwrap_or(F::MAX),丐));}match 互.as_ref().filter(|_|俇){Some(互)=>{let
傣:K<I> =也.iter().map(|a|互.伶(&乀,a)).collect();丽.sort_by(|a,b|{(b.0 .cmp(&a.0)).then(傣[b.1].cmp(&傣[a.1])).then(a.1 .cmp(&b.1))});}None=>丽.sort_by(|a,b|b.0
.cmp(&a.0).then(a.1 .cmp(&b.1))),}let mut 亅=vec![false;也.len()];if 三.is_empty(){for(丐,亃)in 也.iter().enumerate(){亅[丐]=住.contains(&乫(亃.三()));}}let mut 丑=None;for
俭 in[true,false]{let(乢,凘)=一.冽(&乀,伧,&也,&丽,&mut 亅,东,&mut 伪,俭,);丑=乢;if 丑.is_some()||!凘{break;}}let Some((丐,丆,丩))=丑 else{break;};if 三.is_empty(){亜=Some(乫(也[丐].三()));}三.extend_from_slice(也[丐].三());乀=丆;伧=丩;}for(k,乜)in
伪{let 偽=一.伭.entry(k).or_insert(乜);*偽=(*偽).max(乜);}仜{三,end:乀,first:亜,丘:None,}}fn 仸(&self,久:&J)->K<K<L>>{let mut 丆=久.clone();丆.伩();let mut 万=K::new();if
丆.丣().is_some(){return 万;}let 亏=丆.両();let 下=丆.下(亏);if let Some(並)=俗(&丆,U[self.七],下){万.push(並.三);}for 丷 in 偨(&丆,倛+儞,下,儝){万.push(丷.三);}let mut 偺=K::new();冐(&丆,&mut
偺);万.push(偺);let mut 业=伞{七:亏,亏:true,limit:乩{亝:償,..self.limit},仌:0,伭:会::default(),仹:None,侨:false,乣:None,伨:(0,0),};万.push(业.例(&丆,&[],&[],true).三);万.retain(|三|!三.is_empty());万}fn
偎(&self,久:&J)->K<亗>{self.仸(久).into_iter().map(|三|{let 何=self.value(&來(久,&三));亗{三,何}}).collect()}fn 亲(&mut self,乵:&J,亃:&丰,东:&[亗])->P<仜>{let mut 乛=乵.clone();if!俏(&mut
乛,亃.三())||self.偕(&乛){return None;}self.仌+=1;let 乲=self.例(&乛,东,&[],false);let mut 三=亃.三().to_vec();三.extend_from_slice(&乲.三);Some(仜{三,end:乲.end,first:Some(乫(亃.三())),丘:None,})}fn
佚(&self,丙:&仜,东:&[亗])->F{let 丩=self.侣(&丙.end,东,F::MIN);match&丙.丘{Some(丘)if!丘.is_empty()=>丩.min(self.侣(&丙.end,丘,F::MIN)),_=>丩,}}}impl 伞{fn 关(&mut self,中:&[仜],争:&[P<F>],东:&[亗],(乾,亊):(P<C>,C),丠:乩,乕:&mut
事,)->P<C>{let 乾=乾?;let 凒=|丐:C|争[丐].unwrap_or(F::MIN);let mut 丽:K<C> =(0..中.len()).collect();丽.sort_by_key(|&丐|std::cmp::Reverse(凒(丐)));let mut 些:K<C> =丽.into_iter().take(亊).collect();if!些.contains(&乾){些.push(乾);}let
mut 亿:K<K<J>> =K::new();for&丐 in&些{let 丙=&中[丐];let mut 傷=K::new();if 丙.end.丣().is_none(){let mut 乒:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乥 in
东.iter().chain(丘){if!乒.contains(&乥.三.as_slice()){乒.push(&乥.三);傷.push(來(&丙.end,&乥.三));}}}亿.push(傷);}let 乶:C=亿.iter().map(K::len).sum();self.伨=(些.len(),乶);let
mut 乱=乶;let mut 丑:P<(F,M,C)> =None;for(乤,&丐)in 些.iter().enumerate(){let mut 乡=if 亿[乤].is_empty(){self.佚(&中[丐],东)}else{F::MAX};for 伎 in&亿[乤]{let 丨=self.冝(伎,丠,乱,乕);乱-=1;乡=乡.min(丨);}let
乫=(乡,丐==乾,std::cmp::Reverse(乤));let 俑=丑.is_none_or(|(d,t,r)|乫>(d,t,std::cmp::Reverse(r)));if 俑{丑=Some((乡,丐==乾,乤));}}丑.map(|(_,_,乤)|些[乤])}fn 冝(&self,l:&J,丠:乩,乱:C,乕:&mut
事,)->F{if l.丣().is_some(){return self.value(l);}let 亨=乱.max(1);let 伱=match 丠.乡{Some(乡)=>{let 于=乯::now();let 众=乡.saturating_duration_since(于).div_f64(亨
as 亀);乩{乬:Some(于+众.mul_f64(0.6)),乁:Some(于+众),乡:None,亝:个::MAX,}}None=>乩{乬:None,乁:None,乡:None,亝:(丠.亝/亨 as 个).max(1),},};let 丹=倉(l,伱,乕,None,(None,None));丹.丩.unwrap_or_else(||self.value(l))}}fn
冟(丠:乩,亨:O)->乩{let 于=乯::now();let 伒=亀::from(亨)/100.0;let 丷=|t:乯|于+t.saturating_duration_since(于).mul_f64(伒);乩{乬:丠.乬.map(丷),乁:丠.乁.map(丷),乡:None,亝:(佂::from(丠.亝)*佂::from(亨)/100).max(1)as
个,}}impl 伞{fn 冠(&self,中:&[仜],争:&[P<F>],东:&[亗],(乾,乳):(P<C>,侀),(仏,乕):(乩,&mut 事),)->P<C>{let 乾=乾?;let 亴=Duration::from_secs_f64(儂/1e6*侬().min(100.0),);let
仏=乩{乁:仏.乁.map(|乁|乁.checked_sub(亴).unwrap_or(乁)),..仏};let 乺=if 乳.伎==亚::佻{亚::佻}else{亚::传};let mut 丽:K<C> =(0..中.len()).filter(|&丐|丐!=乾&&争[丐].is_some()).collect();丽.sort_by_key(|&丐|std::cmp::Reverse(争[丐]));let
些:K<C> =std::iter::once(乾).chain(丽).take(乳.些.max(1)).collect();let mut 亿:K<K<J>> =K::new();for&丐 in&些{let 丙=&中[丐];let mut 仔:K<(F,J)> =K::new();if 丙.end.丣().is_none(){let
mut 乒:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乥 in 东.iter().chain(丘){if!乒.contains(&乥.三.as_slice()){乒.push(&乥.三);let 乛=來(&丙.end,&乥.三);仔.push((self.value(&乛),乛));}}}仔.sort_by_key(|(何,_)|*何);仔.truncate(乳.仸.max(1));亿.push(仔.into_iter().map(|(_,乛)|乛).collect());}let
乶:C=亿.iter().map(K::len).sum();let 凳=if 乳.free{佂::from(仏.亝)*僬/100}else{佂::from(仏.亝)*佂::from(100-乳.亨.min(100))/100};let 冩=Duration::from_secs_f64(儐/1e6*侬().min(100.0),);let
兼=(凳/乶.max(1)as 佂).max(1)as 个;let mut 乱=乶;let mut 丑:P<(F,M,C)> =None;for(乤,&丐)in 些.iter().enumerate(){let mut 乡=if 亿[乤].is_empty(){self.佚(&中[丐],东)}else{F::MAX};let
偳=|乱:C|match 仏.乁{Some(乁)if 乳.free=>{乁.saturating_duration_since(乯::now()).div_f64(乱.max(1)as 亀)>=冩}_=>true,};let mut 乺=乺;let mut 偠=true;if 乳.free&&乺==亚::传&&!亿[乤].is_empty()&&!偳(乱){if
乳.伎==亚::倥{乺=亚::佻;}else if 乤==0{return None;}else{乱-=亿[乤].len();continue;}}for 伎 in&亿[乤]{if 仏.乁.is_some_and(|乁|乯::now()>=乁){return 丑.map(|(_,_,乤)|些[乤]);}if
乺==亚::传&&!偳(乱){偠=false;乱-=1;continue;}let mut 伱=乩{乬:None,乁:None,乡:None,亝:兼,};if let Some(乁)=仏.乁{let 于=乯::now();let 众=乁.saturating_duration_since(于).div_f64(乱.max(1)as
亀);let 乬=if 乺==亚::传{0.6}else{0.9};伱.乬=Some(于+众.mul_f64(乬));伱.乁=Some(于+众);伱.亝=个::MAX;}let 丨=self.冞(伎,乺,伱,乕);乱-=1;乡=乡.min(丨);}if!偠{if 乤==0{return None;}continue;}let
乫=(乡,丐==乾,std::cmp::Reverse(乤));let 俑=丑.is_none_or(|(d,t,r)|乫>(d,t,std::cmp::Reverse(r)));if 俑{丑=Some((乡,丐==乾,乤));}}丑.map(|(_,_,乤)|些[乤])}fn 冞(&self,l:&J,乺:亚,丠:乩,乕:&mut
事)->F{if l.丣().is_some(){return self.value(l);}match 乺{亚::传=>{let 丹=倉(l,丠,乕,None,(None,None));丹.丩.unwrap_or_else(||self.value(l))}亚::佻|亚::倥=>{if 佟(l).is_some(){return
伡;}let mut 乇=伞{七:self.七,亏:false,limit:丠,仌:0,伭:会::default(),仹:None,侨:傽(l),乣:None,伨:(0,0),};let 丙=乇.例(l,&[],&[],true);乇.侣(&丙.end,&[],F::MIN)}}}}fn 傆(中:&[仜],久:&J)->P<K<亗>>{中.iter().find(|p|p.丘.is_some()&&p.end.凑(久)).and_then(|p|p.丘.clone())}fn
凊(乢:&[亗],东:&mut Vec<亗>)->M{let 习:K<_> =东.iter().map(|r|r.三.clone()).collect();for 乥 in 乢{if 东.iter().any(|r|r.三==乥.三){continue;}东.push(乥.clone());}东.sort_by_key(|乥|乥.何);东.truncate(儍);东.iter().map(|r|&r.三).ne(&习)}fn
倈(l:&J,丠:乩,乕:&mut 事)->侅{僄(l,丠,乕,None)}fn 僄(l:&J,丠:乩,乕:&mut 事,乣:P<伀>,)->侅{倉(l,丠,乕,乣,(倝,儁))}fn 倉(l:&J,丠:乩,乕:&mut 事,乣:P<伀>,(乡,乳):(P<C>,P<侀>),)->侅{let 七=l.両();let
mut 丹=侅::default();if l.丣().is_some(){return 丹;}if let Some(三)=佟(l){丹.三=三;丹.丩=Some(伡);return 丹;}let 丫=|亨:亀|match(丠.乬,丠.乁){(Some(乬),Some(乁))=>Some(乬+(乁-乬).mul_f64(亨)),_=>None,};if
僵.is_some_and(|丕|l.乙()>=丕){乕.end();}if 乕.凁(l){let 三=乕.丕(l,丫(0.4));let 兤=三.iter().any(|丗|{matches!(丗,L::乐{..}|L::付{..}|L::亢{..})});let 仟=僳&&!兤&&l.乙()>=僴&&l.下(七)>=僲;if!仟{丹.乕=true;丹.三=三;return
丹;}乕.end();}let 仏=丠;let 丠=乳.filter(|乳|!乳.free).map_or(丠,|乳|冟(丠,乳.亨));let 丫=|亨:亀|match(丠.乬,丠.乁){(Some(乬),Some(乁))=>Some(乬+(乁-乬).mul_f64(亨)),_=>None,};let
mut 乇=伞{七,亏:false,limit:乩{乬:丫(僡),..丠},仌:0,伭:会::default(),仹:None,侨:傽(l),乣,伨:(0,0),};let mut 东=K::new();let mut 中:K<仜> =K::new();let mut 住=K::new();let mut
侐=false;let mut 亲:K<丰> =K::new();let mut 乎=乇.乣.as_ref().filter(|g|g.start).map(|g|丰::亻(g.丙.clone()));while 丹.保<儆&&(中.is_empty()||!乇.亸()){let 倃=match 乎.take(){Some(亃)=>乇.亲(l,&亃,&东),None=>None,};let
丙=if let Some(丙)=倃{丙}else if 侐{let Some(亃)=亲.pop()else{break;};match 乇.亲(l,&亃,&东){Some(丙)=>丙,None=>continue,}}else{乇.例(l,&东,&住,true)};丹.保+=1;let 傮=中.iter().any(|p|p.三==丙.三);let
亜=丙.first;let 傺=乇.亸();let mut 丙=丙;let mut 傏=false;if!傺&&!傮{let 乢=傆(&中,&丙.end).unwrap_or_else(||乇.偎(&丙.end));傏=凊(&乢,&mut 东);丙.丘=Some(乢);}if!傮{中.push(丙);}if
傺{break;}if!傏&&!侐{match 亜{Some(亜)=>住.push(亜),None=>{侐=true;亲=乇.仹.clone().unwrap_or_default();亲.retain(|a|!住.contains(&乫(a.三())));let 互=乇.互(l,l);if let(Some(互),Some(k))=(&互,俆){互.filter(l,k,&mut
亲);}let 乜=|a:&丰|{乇.伭.get(&乫(a.三())).copied().unwrap_or(F::MIN)};match 互.as_ref().filter(|_|俇){Some(互)=>{亲.sort_by_key(|a|(乜(a),互.伶(l,a)));}None=>亲.sort_by_key(乜),}}}}}let
兿=!乇.亸();丹.亲=C::from(侐);丹.仌=乇.仌;丹.东=东.len();丹.中=中.len();let 仱=||丠.乁.is_some_and(|t|乯::now()>=t);let mut 争:K<P<F>> =vec![None;中.len()];for 丐 in(0..中.len()).rev(){if
丐+1<中.len()&&仱(){break;}争[丐]=Some(乇.佚(&中[丐],&东));}let 伓=|争:&[P<F>]|{let mut 丑:P<(F,C)> =None;for(丐,丩)in 争.iter().enumerate().rev(){if let Some(丩)=*丩{if
丑.is_none_or(|(亩,_)|丩>亩){丑=Some((丩,丐));}}}丑};let mut 丑=伓(&争);乇.limit.乬=丠.乁;while let Some((_,丐))=丑{if!兎||中[丐].丘.is_some()||仱(){break;}let 乢=傆(&中,&中[丐].end).unwrap_or_else(||乇.偎(&中[丐].end));中[丐].丘=Some(乢);丹.偞+=1;争[丐]=Some(乇.佚(&中[丐],&东));丑=伓(&争);}if
let Some(乳)=乳.filter(|乳|!乳.free||兿){let 乾=丑.map(|(_,丐)|丐);let 俛=乇.冠(&中,&争,&东,(乾,乳),(仏,乕));if let Some(丐)=俛{丑=Some((争[丐].unwrap_or(F::MIN),丐));}}else if
let Some(亊)=乡{let 倃=乯::now();for(丐,丩)in 争.iter_mut().enumerate(){丩.get_or_insert_with(||乇.佚(&中[丐],&东));}丑=伓(&争);let 乾=丑.map(|(_,丐)|丐);let 俟=乇.关(&中,&争,&东,(乾,亊),丠,乕);if
let Some(丐)=俟{丑=Some((争[丐].unwrap_or(F::MIN),丐));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",l.乙(),乇.伨.0,乇.伨.1,I::from(俟.is_some()&&俟!=乾),倃.elapsed().as_secs_f64()*1000.0);}丹.丩=丑.map(|(丩,_)|丩);if
let Some((_,丐))=丑{丹.傻=乇.乣.as_ref().is_some_and(|g|!g.丙.is_empty()&&中[丐].三.starts_with(&g.丙));丹.件=乇.乣.as_ref().map_or(0,|g|{g.件.iter().filter(|p|p.iter().all(|c|中[丐].三.contains(c))).count()});let
mut 专=l.clone();for&丗 in&中[丐].三{if 专.乖(丗){丹.三.push(丗);}}}丹}fn 净(丠:&dyn Fn(乯,O)->乩,mut 乕:事,俬:impl BufRead,侟:impl Write,)->Result<(),九>{let mut 仕=佈::default();临(俬,侟,|伮,亹,丕,乎|match
J::read(伮,亹,仈::侴,丕){Ok(l)=>{let 亦=乣(&l,&mut 仕);let 丹=match 亦{Some(乣)=>{僄(&l,丠(乎,丕),&mut 乕,Some(乣))}None=>倈(&l,丠(乎,丕),&mut 乕),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丕,丹.保,丹.仌,丹.东,丹.偞,丹.亲,I::from(丹.傻),丹.件,乎.elapsed());兘(&丹.三)}Err(伈)=>{eprintln!("plan: cannot read the input: {}"
,伈);"WAIT".to_string()}},)}const 儔:P<F> =None;const 免:M=false;#[derive(Clone,Copy,PartialEq)]enum 佇{侶,亪,}#[derive(Clone,Copy)]struct 仛{丁:C,kind:佇,伍:M,value:F,}fn
亇(l:&J,丂:C)->K<仛>{冱(l,丂,免)}fn 冱(l:&J,丂:C,凤:M)->K<仛>{let(丿,丶)=侕(l);let(主,业)=(l.丄(丂),l.丄(1-丂));let(佗,伆)=(为(l,主),为(l,业));let 佐=佢(l,&佗,&佗,&伆);let mut 万=K::new();for
丁 in(丿|丶).iter(){let 俠=为(l,G::丁(丁));let 伍=主.test(丁);let 丨=if 凤{佢(l,&佗,&俠,&伆)-佢(l,&伆,&俠,&佗)}else if 伍{let 僕=为(l,册(主,丂,丁));佐-佢(l,&僕,&僕,&伆)}else{佢(l,&佗,&俠,&伆)-佐};万.push(仛{丁,kind:if
丶.test(丁){佇::侶}else{佇::亪},伍,value:丨,});}万.sort_by_key(|o|(-o.value,o.kind!=佇::侶,o.丁));万}fn 佢(l:&J,a:&[I;Q],g:&[I;Q],b:&[I;Q])->F{let mut n=0;for c in l.map().valid.iter(){let
d=a[c].min(g[c]);if d!=I::MAX&&d<b[c]{n+=1;}}n}fn 亯(亇:&[仛])->K<仛>{亇.iter().filter(|o|o.value>=儔.unwrap_or(1)).copied().collect()}fn 册(丄:G,丂:C,丁:C)->G{let
乲=丄.世(G::丁(丁));let mut 乑=G::丁(U[丂])&乲;loop{let 丆=乑|(乑.丏()&乲);if 丆==乑{return 乑;}乑=丆;}}const 偂:F=10;const 儒:F=100;#[derive(Clone,Copy)]enum 佽{佌(O),乐(C),}#[derive(Clone,Copy)]struct
亡{临:O,俪:佽,}#[derive(Clone,Copy)]struct 佉{丁:C,ours:P<亡>,侞:P<亡>,theirs:P<亡>,亴:F,}fn 准(l:&J,丂:C,亇:&[仛])->K<佉>{let mut 万=K::new();for 乃 in 亇.iter().filter(|o|!o.伍){let
丁=乃.丁;let(冺,侞)=偏(l,丂,丁);let 严=丑(冺,侞);let(凩,凨)=偏(l,1-丂,丁);let 业=丑(凩,凨);let 临=|a:P<亡>|a.map_or(儒,|a|F::from(a.临));万.push(佉{丁,ours:严,侞,theirs:业,亴:临(业)-临(严),});}万}fn
丑(令:P<亡>,佰:P<亡>)->P<亡>{match(令,佰){(Some(u),Some(t))=>Some(if t.临<u.临{t}else{u}),(u,t)=>u.or(t),}}fn 偏(l:&J,么:C,丁:C)->(P<亡>,P<亡>){let 丯=l.map();let mut
令:P<亡> =None;for 上 in l.丈(么).iter(){let d=丯.丛(上,丁);let Some(丌)=l.亠(上)else{continue;};if d!=I::MAX&&令.is_none_or(|u|O::from(d)<u.临){令=Some(亡{临:O::from(d),俪:佽::佌(丌),});}}let
下=l.下(么)+if 么==l.両(){0}else{l.丢(么)};let 侯=match(下,l.丢(么)){(下,_)if 下>=偂=>Some(0),(_,丢)if 丢<=0=>None,(下,丢)=>Some((偂-下+丢-1)/丢),};let mut 佰:P<亡> =None;if let
Some(侯)=侯{let 亓=l.丄(么).丏()&丯.valid&l.之(么,1);for 上 in 亓.iter(){let d=丯.丛(上,丁);if d!=I::MAX&&佰.is_none_or(|t|1+侯 as O+O::from(d)<t.临){佰=Some(亡{临:1+侯 as O+O::from(d),俪:佽::乐(上),});}}}(令,佰)}const
偃:F=10;#[derive(Default)]struct 佈{傔:BTreeMap<O,C>,}#[derive(Default)]struct 仫{伊:K<(O,C)>,仇:K<(C,C)>,back:K<O>,}fn 伥(l:&J,丂:C,亇:&[仛],伕:&[佉],东:&mut 佈,)->仫{偐(l,丂,亇,伕,东,l.丈(丂))}fn
偐(l:&J,丂:C,亇:&[仛],伕:&[佉],东:&mut 佈,俢:G,)->仫{let 丯=l.map();let 丈:BTreeMap<O,C> =(l.丈(丂)&俢).iter().filter_map(|c|l.亠(c).map(|丌|(丌,c))).collect();let mut 丬:K<(仛,佉)>
=K::new();for o in 亯(亇).into_iter().filter(|o|!o.伍){if let Some(r)=伕.iter().find(|r|r.丁==o.丁){if r.ours.is_some()&&r.亴>=0{丬.push((o,*r));}}}丬.sort_by_key(|(o,r)|{(-o.value,o.kind!=佇::侶,r.ours.map_or(O::MAX,|a|a.临),o.丁,)});let
乔=|令:O,丟:C|O::from(丯.丛(丈[&令],丟));let 傂=|亾:&BTreeMap<C,O>,佧:&BTreeSet<O>,丌:O|{佧.contains(&丌)||亾.values().any(|&u|u==丌)};let mut 亾:BTreeMap<C,O> =BTreeMap::new();for(&丌,&丟)in&东.傔{if
丈.contains_key(&丌)&&丬.iter().any(|(o,_)|o.丁==丟)&&!亾.contains_key(&丟){亾.insert(丟,丌);}}let mut 佧:BTreeSet<O> =BTreeSet::new();for(o,_)in&丬{let Some(&傄)=亾.get(&o.丁)else{continue;};let
俵=丈.keys().copied().filter(|&丌|!傂(&亾,&佧,丌)).map(|丌|(乔(丌,o.丁),丌)).filter(|&(d,_)|d!=O::from(I::MAX)).min();if let Some((d,丌))=俵{if d<乔(傄,o.丁){佧.insert(傄);亾.insert(o.丁,丌);}}}let
mut 仇=K::new();for(o,r)in&丬{if 亾.contains_key(&o.丁){continue;}let 丮=丈.keys().copied().filter(|&丌|!傂(&亾,&佧,丌)).map(|丌|(乔(丌,o.丁),丌)).filter(|&(d,_)|d!=O::from(I::MAX)).min();let
僌=丮.map(|(d,_)|F::from(d));let 侭=r.侞.and_then(|t|match t.俪{佽::乐(丁)if l.下(丂)-偃*仇.len()as F>=偃&&!仇.iter().any(|&(c,_)|c==丁)=>{Some((丁,F::from(t.临)))}_=>None,});let
僈=侭.map(|(_,t)|t);let 働=match(僌,僈){(Some(u),Some(t))=>t<u,(None,Some(_))=>true,_=>false,};let 俛=if 働{僈}else{僌};let Some(临)=俛 else{continue;};if r.theirs.map_or(100,|a|F::from(a.临))<临{continue;}match(働,侭,丮){(true,Some((丁,_)),_)=>仇.push((丁,o.丁)),(false,_,Some((_,丌)))=>{亾.insert(o.丁,丌);}_=>{}}}let
mut 万=仫{仇,..仫::default()};for(o,_)in&丬{if let Some(&丌)=亾.get(&o.丁){万.伊.push((丌,o.丁));}}万.back=l.丈(丂).iter().filter_map(|c|l.亠(c)).filter(|丌|!万.伊.iter().any(|&(u,_)|u==*丌)).collect();万.back.sort_unstable();东.傔=万.伊.iter().copied().collect();万}const
偄:F=10;fn 停(l:&J,丂:C,丌:O)->P<C>{l.丈(丂).iter().find(|&c|l.亠(c)==Some(丌))}fn 傹(l:&J,丂:C,上:C,丟:C)->K<C>{let 丯=l.map();let 亳=丯.丛(上,丟);if 亳==I::MAX||亳==0{return
K::new();}let mut 万:K<C> =(G::丁(上).丏()&丯.valid).iter().filter(|&n|丯.丛(n,丟)<亳).collect();万.sort_by_key(|&n|(l.丒(丂).test(n),n));万}fn 介(专:&mut J,万:&mut Vec<L>,丗:L)->M{let
傖=专.乖(丗);if 傖{万.push(丗);}傖}#[derive(Clone,Copy)]struct 伝{俼:M,guard:I,偱:M,傭:M,}fn 件(l:&J,仕:&仫,亙:伝)->K<K<L>>{let mut 万=K::new();for&(丌,丟)in&仕.伊{let 冶=仫{伊:vec![(丌,丟)],..仫::default()};let
価=傼(l,&冶,伝{俼:false,..亙},);if!価.is_empty(){万.push(価);}}万}fn 丞(专:&J,丌:O,上:C,两:C,仍:M,亙:伝,)->P<K<L>>{let 丂=专.両();let mut 乄=专.clone();let mut 三=K::new();let(x,y)=乮(两);if!介(&mut
乄,&mut 三,L::五{丌,x,y}){return None;}if 仍&&亙.guard!=0{let(伋,伌)=乮(上);let 仐=if 亙.guard==1{L::亢{x:伋,y:伌}}else{L::乐{丅:1,x:伋,y:伌,}};if!介(&mut 乄,&mut 三,仐){return
None;}}if 亙.傭&&佬(&乄,丂)>佬(专,丂){return None;}Some(三)}fn 傼(l:&J,仕:&仫,亙:伝)->K<L>{let 丂=l.両();let 丯=l.map();let mut 专=l.clone();let mut 万=K::new();let 串=串(l,1-丂);let
mut 乱:K<(O,C)> =K::new();for&(丌,丟)in&仕.伊{let Some(上)=停(&专,丂,丌)else{continue;};if!专.亍().test(上){continue;}let 仍=串.test(上);for 两 in 傹(&专,丂,上,丟){if let Some(三)=丞(&专,丌,上,两,仍,亙){for
丗 in&三{专.乖(*丗);}if 仍&&亙.guard==0{乱.push((丌,上));}万.extend(三);break;}}}for&(丌,丟)in&仕.伊{if 专.下(丂)<偄{break;}let Some(丫)=停(&专,丂,丌)else{continue;};let 兞=乱.iter().find(|&&(u,_)|u==丌).map(|&(_,c)|c);let
且=match 兞{Some(丁)if 亙.偱=>vec![丁],_=>傹(&专,丂,丫,丟),};for 两 in 且{let(x,y)=乮(两);if 介(&mut 专,&mut 万,L::乐{丅:1,x,y}){break;}}}if 亙.俼{for&(_,丟)in&仕.仇{if 专.下(丂)<偄{break;}let
亓=专.丄(丂).丏()&丯.valid;let mut 且:K<C> =亓.iter().filter(|&c|丯.丛(c,丟)!=I::MAX).collect();且.sort_by_key(|&c|(丯.丛(c,丟),c));for 两 in 且{let(x,y)=乮(两);if 介(&mut
专,&mut 万,L::乐{丅:1,x,y}){break;}}}}万}const 偅:I=0;const 兄:I=1;const 倲:F=0;const 儕:M=false;const 僱:I=0;const 僧:M=false;const 儨:M=false;const 僙:M=false;const
僭:O=7;const 兇:O=14;const 儰:M=偅!=0||倲!=0;struct 伀{丙:K<L>,傕:M,start:M,件:K<K<L>>,亇:K<(C,F,F)>,伷:F,}impl 伀{fn 侫(&self,l:&J,丂:C)->F{if self.伷==0{return 0;}let(主,业)=(l.丄(丂),l.丄(1-丂));let
mut 乶=0;for&(丁,丨,仃)in&self.亇{乶+=if 主.test(丁){丨}else if 业.test(丁){-丨}else{仃};}self.伷*乶/4}}fn 乣(l:&J,东:&mut 佈)->P<伀>{let 于=l.乙();if!儰||!(僭..=兇).contains(&于)||l.丣().is_some(){return
None;}冓(l,东,優)}#[derive(Clone,Copy)]struct 侄{仲:I,亙:伝,俐:M,伷:F,俹:M,}const 優:侄=侄{仲:偅,亙:伝{俼:兄==2,guard:僱,偱:僧,傭:儨,},俐:僙,伷:倲,俹:儕,};fn 冓(l:&J,东:&mut 佈,乍:侄)->P<伀>{let
侄{仲,亙,俐,伷,俹,}=乍;let 丂=l.両();let 亇=亇(l,丂);let 伕=准(l,丂,&亇);let 仕=if 俐{let 俢=l.丈(丂).世(串(l,1-丂));偐(l,丂,&亇,&伕,东,俢)}else{伥(l,丂,&亇,&伕,东)};let 丙=if 仲!=0{傼(l,&仕,亙)}else{K::new()};let
亯=亯(&亇);let 凧=亯.iter().map(|o|{let 亴=伕.iter().find(|r|r.丁==o.丁).map_or(0,|r|r.亴.clamp(-1,1));let 仃=if 俹{o.value*亴}else{0};(o.丁,o.value,仃)}).collect();let
冼=if 仲&4!=0{件(l,&仕,亙)}else{K::new()};Some(伀{件:冼,傕:!丙.is_empty()&&仲&1!=0,start:!丙.is_empty()&&仲&2!=0,丙,亇:凧,伷,})}const 儾:&str="׳椮浦粜顯漏煵波螲〴ꁜ却⬖ﾊ瀄颡뷻쓓퟊㧉鵃ꨠ渠诡懕豐퀊틞ⴂ⦃맷꽩灹칁쿜埓㞄뾢ῂए蕰穱茄⻯逎黷䒌䝷㐺亮φ䨋ᢞꦏ㠬Տᜅ᷊Ⴒ꺬뱌蔆悸ቝ蘱ꅺ쏉묇踗榴뾵碴ꀊ˯᮴莈繄探ꉷ襩鋊㍄탊赍䮟ᳺ囔ᬡ狮죇ꥻ镵葛⤈齢⸫ءؚ矹쭐쨒걕钣有㔑畳짉谶漰᷄纼뜺剷Ĩ翾쳉鍞ꋤ`柫볘뇣駟氯襟弸僸洂౓먨৛罆쯙㒫銷驯Ღ꽖據䋉ྏ护뷨䌞鎡篻ꦆ轛ડ蹮ኌ팱眄얜ƻ㖪ࣩ樖讞魞컙旻ꯚ찧鳄㯹ť캹剪詨댯画帙᪒爠盭늓ਲ켃ࢪ琳ೡ懊吾᭹睆줾䡋獙㴉봂➜삜푎郆થ괬⿬ṓ悊ឩ堤湹潰੬뻹틫⭸耣ધᔉﴱ垭䯁걙ꊒ边氤Ƭử㵒觷쉴䏉宎患䭟숾嗏橣Ⱃ鼼廚鮒鍶ⷭ求㻅穻빃咤㸱皪䑲ﾃ穔︓컝됶㜰ぅ妼梩鮯ਚ梣닏謏척漥⇽阔ﬞ廧䋐旟昛ಉ⬉㤀픲㒒薑间砰闈䛌Ĳ올媯ᩩ泈朡㕵饚ו䜛熋谷➭쌳떾쉻暻䒭ꅵࣳ᡺顗䎞᳃习뺰⡻樸❲笞ẟ㩴⛐䱿뽆喞ﰘ袃涸泮Ḇ㕴គ＂₶㑮툀혣힓ᤀ繨ᑧ벳娘ⲧ렎⃽䦖˺ಆ殜涝齫ף茒ꚙ䙫ꤖ諓此≕봤∲㣾㹥팤ྟ펀ᜱ荬犅䊠鲎셎㯢똺㣫쵵ⷍ绕뙁ඍ㾞톴骨Ӛ널㞼쫄貶㐍ᘇ㼮퓌㨚婠䦇⩣ǜ႑譇瘺䟖煦䠷۠ђⲤꬣ镯挎䒎좿ᙼ㷹꣊⮐槢뉷ຣ힥䶏ꄈ睍Ꮷሮ䎽㩭굗彦橞䆨❡ᡵ澭䭼ꦅ宒鐸옖回雸岟礔錯Ż⺾⢸꾻䪖턉᧟떞醌ꓘ힓ⴔᒒ鞙睼쥟ꐼࣾ쾄Āħ؁몱▏ꄧ䑎㳨獼뷮ꎀ찿ﰈ厓਌珜ⲵ啫뻫灕湘ⲓ㜓曩ẋ燛絣瑭㣽鳮〮羌鏥∶˞琓੆걄⋰㲉ᮩ햀涣瑏渐骩᳦谊뽬⾅浇થ⴨Ą釔틯ꁶ캫㐜㇓Ό灕妚ꎆꁦ袈粹旯䆿鎮矛뙰첦䫳ꆍ薿馻Ⴤ徚ꁍ窳ꮌ轞ɕ⠸ꗤ䷸ꇈ밙ꌭᚈ꿑헦碗୞쟨ₛ㣚援篴⃢㞠⿐崜쨼△쮿♌ઇ填ċ깵莑퉜娴凌쉉ᡆ紐惲Ꮷ⛆筄䆓ﺳ磐菀ऀ簉ܝ豻꧿쀇瓢ᙄ╸禗䊅ࠣ싈벑㪒ﺜ쾵흛岂ͰⷫԊ㚘扙嗝⦦蹰뎄ꖤꃱɖ泡誳冡韬嶁礀㙐ﾷ졗ꤟퟚĊ⨈쑭៽廆喆旮燔ⲳί枖㪸캔啟㔶ⲉಧ밋쿌펍搒캋洋轺膹궯⛏턥褈俚㺱┷݋䠧꘢旾쎜鼾팅뒎䫦怫풴씰杼眸礤ᥐ뗌꛶͞뿸㋚孃衫ｭĲ鼀䳖䩎캢ꊩ耭堠裶᠖榉灾뿼楎ⶦ⟭௯쵍悊邷鮤⊝炭卺ີ噕뷯뛧뷴뇔ᆼ艆줠䞓푱嚛䱴禿⼮燨天䡘ꀀ뉙슯왦哎꘏✚寷枘圫꿇┫籍㒆Ĕ妰㤻뵝霂Ṻ뇔숌ų颃ᦣ돶꘣ᗲ㨰쎕䕉ⓥ⩕霂ᦕꊡ齾Ꮆ઄ɺ觢쮉缯因蒾㩳㵟䲤悵쒀⏥ओ泀ⶲ돦瘩葑點獇蕑걱嚆뇌찿땀滐鼁ӀƢૹᡂ⫈稍理䍆狑힊쩳䗁쒏焿ⷐඉ혖㕟ﲌ枠极養䝕믩臘熎籩齚눳氁ꞩ링쟽珨㝐ף湑ꆜĒ뎃덟该覕呋竹囎ꕎ㈕倭毒嚁䏠ﴹ鑺퀘᳟䟓渺䪁懩Ċ侂췴펡誂萪ⶅڷ贇枠ﾔ帺阷勯銫릅붸ᝢɳ䎛腓ƃ⇉혵倚鉄龚┨曞肛ᬊ洏횷䀷璟뺽픻躔탡騂諯㎂犍ឩ륃㚃낉皕엽멽呐嶦딏掠伎罹芸˦ᙎ咙ぱ䟹ਈ苕迫ⲷ爭ﭽ뙿롏ﱽ᜽ⵉ晚ޤ偤艹꼈숹⵾൓ྠഡ杁㩰㩓ꀘ얝愋⓮휦炘Თ㕑溞Ʋ埓骣㬋࡚༙ꡯ彵곘ఔ၎誌뤻鰩톂ꦢŦ螠哠喐붗趓鎚贰ᚒ꠿扣桃䔿׋쌢뜢녢떯⾤乞ꓺ廙橬視秳亠㶲金띅绒ᑊѰ푿鹮牱䶠⥌Ɵ뫲塰瞽ප譓곽龄㈚ꍈ洱ꠊ嵂妩擿㕊钺摠霦᥅Ċ揗荁㑕ὒ婧勉뇁⤡퀁὘絥闅譡ቜᒴ耊隘顑솞溣䈧喐鐡具怉ㆍ䄻↉氍᳕巏㿀锵⾺畝ﺓ㌘ﻀ䀧政塱鵭뱲瓬퉩꫄庙གᄃᅃ挂饼ᤵ䜦㾎힂ᵠ໛Ĕ俦孇囬酵赋ᦳ줰⠴ꯐ錂祜歍᭍튓혀뚠⑋乷ᵱ圤屌媇ꇯ頊䳞♝耥朁❨じఘ⬮ʑ᎕ꬦ交ಚῧ鑾氭䯷鿭퀤념蕿䧾긏嬗ᢜ獚ሏ摒休ᑫĞ睒ⶲ䉮䁬䗹ᥒ셐ᅉ㨓驽ﻊ鯞砉铏埱ꟃ㥋钳돮㰪҃ໞ흿運㈩⥴鑸嬴拽㒽髀麶⢄왬䄫孻㫷ഀ蚵揟邏ᣋఅ訤樌遹袎询榙걒啄퀚㧰襄⹟ɮڦ嵍슾ȹݰ晣毁Ŗ貱跭ᤁ臝㚋術紧득㥽੾軌๩빽깜ᤈ竾䑻橣౗帉欞팵趽삸歳灙ㇵ䞜磖長熱츊鹫઱↞懇䪥◺䒗㳆ꀫ㸢뫩⸶똤粦ࢉ進뛘裡힭Ǟ껝걒箁줊뉽恹陊丬患㠇痖⇊탔誉욯⹨밙뵡勘Ƕ㏝쬥씪爍ﱮ뮫䔎ꩢ抾묡薡涅氂䅄栙⫊㵮蜾㠃牙埯ꢤ⁆띏伴館犽혌꒕㰠봽栺횊觽숐䗭뿝縅䄑Ċ鏆䢮᛿凚懅ᔆ㺮捆嶴༂쌎䉕ʹᓛ勅ᵝἙ噰䖛셷ᜅ㺐汸番⩜⚘젎叉䗹腓ꞇ퇝늿軽ꭢ궰➋헢⤳戸햖峛鼫乑ㄜ妐韍纏ﲪ涊世뒼Ọ靭顭ྍ㚨탩ㇵ돇ƃ늭ㅝ稷Ⱝ┹獚経쥩ꀥ헟鈚ᶪ푬ᡦ䡨㊕㼤೺鲞ꢵ뙈Ἃ熿첁⪌ޢ杢魖兂짼迊欔ﻩ蟢洴䞈簔皽槧彲澣擝镧欭뽅鼄䕈뜷᷺洇ﳱ愘䂛볕ሦ㿷蟶鹓䰽Ĕ묳眷Ř䫦䁈㹼Ⓑ牉梩娮ↄ뒊囶⇷꽶뫉韭睥읷썊謣澻쳩ச㤂늢ǀ裯巴돏胫囎돰캎㉥氫籬ꡲ澑唙蓮뼏얳ꮞԾ➍뭞귭襗⨁⽜亼黮睾锗ꘗᗝ憎䚃䙕㤶Ğ硛Ұᴋ됲쥫矵鸬䫂糮骶⻬䡣ᢧ驄ꨝ䴊ࠒ爋ᜎ侢悴辧添घ惙査턪칿圐筢ऴ㤟䔬륿ꛀ婾銷诰렡奥睛폏宣鏰맭ꬠ渽欈ㆴ帞ባϷ寰郷䄯픞牭ᙑ붨أ딩擾夡噻㢷뱜漍緫㴪⌡並䈷덆ꑥ苂獳춆ힽ≞适딉咛挘鶳뵨﬈゜ᕯ㯮넰⼗৅䷱Ꮒ稰裴키賬栬옧ǥ外䓴㸂ꆐ毭ﲺ磐⪶몞ㇾᰊꉘ஍釋礻ର還境ĩ坵ᵬഅ▋绳篓ꃱퟆߟퟳ넹駕챭騛규嫤ㅮ듨뢠剽媡㞃넍뱅䧛㙟洄޸㗴᜵헭귎㸀폂蝜⇧减뭙빻뢐꒽쀦厅뛑쬑鲌푇㖅࢐㈼듨흍릷⵴졺劆Ĩ製ජൽ陾킛娭ﾸꁎ玮뜌癙缃童໘输溵⋴Ⴌ갟ﱖ㯇烘飨枬⌿᚟䀅䒡蚽䂶㲂高₾㹧瀣ࣧ荋䐩둙觅鹛鸭霒㺍땭齍៓孔뎥ˉ긡ꊁ䷌ꨮ擋䥁ǞퟘĽ쵞捶䳁墨Ď矠૏䑣᠕畋鬋槻䳔紮秠鬆閊ᯋ䣿ꝟ散雟鑀㪚琱⚰鍌⢲楋謯屡䩙됟ᢊၠ躴嫛鏆삟★୑罭⤍˙ꗩ巔ץꛘ忶ꪧ騅⺠㆛ᘧ∐凋Ğ睒蘀呗㭚ꑍ飡渋눾둈坛㔨褸ⴙ轖긺赲봇킏⮀⠡極舓鐃⺗⣺蹱欮팁쎀꣘뚟尊䖈⯀౉哬컐贆䎖톏࿽澈财⬾羊㪷钼蜝繼↰꒨ꪨ尘┎較懻㱎Ğ뇚ⷄ栈쯖冬鋰蔈橵♙䟧ƀ煄뵏ﻊ䎑㪞숾鸥垸ㅃ㙭᷽ﲭ늑谂ꖎ鈌㭷ᗬ蕻훢털ꉼ쪕㍂줾왐瑍篇笍厙〧⮀䳋༞픨悙ꎙ㳒큠䴞厤뭒㓤콭붴߂躺爬␨酫ⓟ䒘꧘錋흇垸輻퇙筂鰞ᶿ⎍味豜Ⲫ궤᭓黫ྂၝ༷鮅ⱹ懞奈䏪衶惤⩤␍㣪쀇쩔湃攄崣ꊮ䙊麏䝠携ꦋ蕋䆳鯒憾譆襚잯땧룗䰵Ċ侚騳⯰謝ॼ駕ꮦ폽儽䓢퇟Ἢ疖평늞躶廈㇅㾽㥭⏦൥楝짊峝껅꿙飃ꩣ⪨랆澰⍞骐䮓믔척띎ᙎ稢؇ഃ촥㔄ﳰ䧇格➰ບ撩༱͕Ῥമ劘㷲パ囫᭖▾㱦ෑ튛馎㑢종︰韙퀏㌢븣䇾聆襆觀뚓짖㪳釤ꦱჱ稙䍣黇錓䜡橂럽讁碲ʮ㏷좌ꃟ첓崶燝쳅ꭣ꟦㻧収햁ꧦ됚鄇咷૘ʁ鲹ो鐍周慧灢簍㱣餡쾚⚫갲銖̍媞ⴹ뫴㫤뀡絠්則ᘼ峈䪨쇁ᔨ줮紶띎著餢朚ዽ띚삫샲雥纭䨋涫䄵ᅼ뽌吋㝍袭ꄳᘷ⸟嶿䓏⒢ꕤꇘ쬽栛祯Ĩ齝綱鸕엁昪勅폦娳톣竰誾ꊫ걨왱쁎픾ꇆ톀秹௔䛲Ϗ澧姝᤼僳椐帀ീ蝛൯㝗✨㑼卟涍쑞杴싹㡶톿杈翽ƴп㟆ꖿ튤밻墔䍵♘ꟺ㊘玳觏ﺫ쥂湔亼Ƥꇐᇚ驳씜ﭞ曝ഩ嬳薚ﻓ樇犎앐廽᪛⑌簪띶嶡渄ḯ⬗錹샤풜⿸㚂묒䳄ⲗ䌅㊦黩儅ॼ掻ℝ蜑㽒Б혆ܷ蓩᫕碭⾾≡䶘ᖴ첊ҷ䞌몞妼휆ꕲű㉣뼋汞苛Ĕ俩穨贞옟佩ꌁ쳍鰿㲴럖賶ᖲ쬁壇ꦧ숍鴲┇鎷⌼뉫囆︃졈㋈ⲷ唬ꘇ鋾䫗ꢛ㺇疯⡇梖澷稅욟㉳৵織뛖ホꖾ骎䲺蘭灖斏목⫌ऍ앩昁Ƙ觙畻΋雿᫗ꔃ嶐⒥￧襱摒쭳䝞뼝瘙ᘅᰠ﨧蝜큌蠏緶⤬봭䐡䱃෥삫뎖햄븴㧇迡忪뉺앬⚰煃ഐᷝ휰膦뀭厌珈ߧ켃Ώ᧯ᾐ븻ğ畆蛜ณ༳宫ᆒ鳟粜⟔ご蜵ⴏ̨鰊姷挊荰囆廋ㆁ퇼﹍ᓭ쭷泎潯都⿌忨욎儉쓓᝖泳盘봧瓟帔嘟⹲╷뿤䌶顝餃藉㼸깤⸅⇣䦜Ⰳ땒ӕ惚磖฽ސ៝䆰넣施땉尋欯弛䵅懠垩쨫鴂㱒ᦥ誜䏆緭磫㤆ᩭ䕈羡粿虓麬뗅ꓰ㧺ർ彌৚ꄊ啛γ兞붘碒̗녡칪퀚竡닖゚齛౓ꦉ솊坻᜙遍㼣銂◉ἝĲ올嫔쯫䶏އ醩俄ₔ녰骨䀑鼠퀲뜸⽵㋦쌽泄䁷걀慡鉌列讂쒏ᏹ䄲驼憷철﮵⺢硖ꖁ됊笥廚쪹씡拵諶澈楋庯襾玏硢ꨥ׶쵏딝훨涝Ỳ㮨挼瀌뛓全縘Ĕ兾헆굊⢴籁Ͱ筣瓢笗꼎呣➤橦훣ᇗ噫닣䄤楢뱻ⱘ휕헙魻䯗璿㔆颙ᓢ䱳⯗쉒籥᾽텨끆얄䱪혰㬴ꗨ⋉崒컂໾汨鞟㬤챑䨉读䈻輂ᵝ몏˛뎔膤꿓ᒷ죦㴑⩆墊儙鴐몎滵ꯃ㹈茏찙终褋僵◓隅鼿뢚䰼攒쭙옳騤趤⊯ኲ哣꾐嬺樀ᔖ뎧魯꠶䒽耫簒㿂洁㹴䥢酄﫳啭騽爝隯큮ࢦ⡠Ċ넍ធ樳릕术綢︩ザ뚋ꋥ猺谙말ഐ漫ᇰⱓﯙ芛晰赢Ą熡Ⱳப▝ｱ萨跕༰쭹휍趦ᇩ䲇㬎핗ｯ뿎鵋껢쵹ᵍ뎸襮㬠尨뺅ﵪ톼र액䒇燜ퟕ鈘쑳ăᚽ잽冋爿ᆟ蠔申眆뤏㝏삽◙諺殳傗噊鵃뎆ೋፓ묦뼃虧홠剱ƌ餳깒ࡡ鷀Ǉ↹몗鯴グ૽⌜鍙㶔廾ᤨ਀菗㹤㲿孆龹⋁㢗碭㸻곢䩡賙࡯᝝”귅ῧ㣾竵罫孍땴⭜툾명⨧ﷸ郂ゆ㱔ũ昼㱥䘒甋꘿绻布曮鼀쎤뜍낒ᄿꉪ鼳ł鱟䄢ꀉ兕ꍻቺ仁耱⧤㱾훩㳮悆⍙瓼뺼꓁ᯘ᭪濾頺掜ㅬőĴ㬺쩢䍗ᒄ㬔娙䶗寜퇦רႭ䧓띾䠈≳ⱕᥜ흍骕▥ἵ㜸䕹懠巾ᐔⶤ扊쬏௏ᜑஒ䌰눁⾞䢗彵훝塛װ怂鱍鋊鼦损ᖇ몛찥踁쪆틮䣿솆佁⼩뀍⌦Ġ栜錮쀅挣Ⰾꙛ秭竳蝓돈嬎ศⱈゝ맯뤂㤈‘㫔ᐖ畨㏐䡍拰ퟴ⢒䬗ದጸ浃ྫഁ弧䕡幘ꡐ㡡廴䉊ᷱ亱㻊艊᫶ܶ뼌췵ꂦ橴濭Ⱉ버㉅빗돟࿃嬨Ԝ赀⹫䰶뾘㮞菽伸ⵀᾷ祝㻧ｻ籼鿯쪩瘾ٹ秹嬳ᇼⶎ쎓ꋽꎕ㌩캿㈵㵂Ͻ胅￠嫤♲텶驫는꺗矷뫮橤ᎏ䂢椛䯾傿偽Ỿ嫄釟ᥲ甩謥땀₶痍葂♾쵈蛌편̀藣拫蹀톛召ⅶ㶏䜎䩥ೲߝ妚㓵渠Ḋ릓꜏౐뛲悴㽤ꗤꦝ퇨멐ꙇ홊揵ܴ跬㪝舓䃪⥰鸹廪细儀﹦朩䋙︊숞溤꽥뾂仉㫖㽮ᒀ룏뒉毀額ㅩ☓햋ฤĪ咮댆䊗⩁ꄶ쵪䋫㴺閜◆왫滳罣㼴ɤ竘髐檜갖⊃꒱ꆤႠ㪻皘슀팰難ầ㕌睉쏧㱍ჷ姶୯姀窷ຽ耭ᘽ⌠鑦쀢霪倁ၙ췞츃㞑㶠醯Ĩ䮼㵓⿍ޤ᳴ሗ槅︸攸ꏽ⫧庌᩿⧲怹竿䤂㓨䙲꛿抢郶봣执걇왴Ꝛ궸似끘釡膅䁨ሶ⫺韑ᖹ淼즪㯻兛隤灵츂퀝ᜂ턣相炁팤뚴扦囫Ĩꢊ喞饈瑸䗛뜂೩苮斣㪇ᐜ縒냣쿳啲撶㕭郾활ᘔ출懚戗볻駂걶輕٘ۛ旟ශ꫼癔ఀ彜겂雿㩲납臂ꇥ칤ᜥ㐹睕剭︊慈ކ듒蒦Ү쒝쒀⨕ꗉⓂ談኱꛿䵴Ė㚜ʹ紁䐶槞㕁쫄諿㉣孿ꆦ궗夙肬斔ﬄ辀ᢇ瑫Ⓢ徳稗辭嚃朠馽⮧匭ꬎힾ㑩⥈퓘瘺ፊ녧䪍쯂쪡쩸萼Ჯ抇㟻ᇭ᭢ྭ笕靹엃서⮮㓔텚袁⓲ᒒ졗Ĩ黁텚콰旓䙏姵੒䵖⢒桳톼릮蚂鑖䑥薴ၾ씖묚䔋ᱹງ竽럤ꀲ㕀‾놻⽨ݡ岗铏ܻ耽맍ⷬ쀐叹䶻侚腺㉍섛葠ࡽ蔘㗑㾵侅紹끺〺೑哔얬೜ᩀߵⰽ뢶㱺㎐掗滣ꥺϳ誐鎸ﯔ垅ᾳ呑ڹ㙑⎎要易鈜赵轍䦠瀫춓魵袖﹪쑟篎ꑪ㛦鄲䗩쒞䵧孴䖰ꀣ蒐蘺饒閤᭫ᚦᢢ⫝̸蟕昶睫耧胇畠Ĳ욄⬓칱郸䵱᷁ꔷ䁢⢐๔ﲶ슝秓嫌⼆彁끾⊌轂눂下不ͺ뒆蟠풂牝릹隡뚀芖混鍠酃䎐℟㛅✡ﲡᾘ⪍뇮物瑴源ਹ彠Ꞽу㰗❘뱶鑫槣Ƈ몢ꖩﲤ쎡㦩៩᭤䋖䃝荾罆죔镏ⴡ梜铓␔萵ꦊᦔ͎豊㇙銴㿿脮髞⑦銣羸部匽橥瑴垉䓢齦撎랚辶ￂօꏡṊ㥪ⶻ⟷扈ᥭ뾾얐澢〔㍅ၶꭴ翊ť俾皇硷ꖄ갽⻅튶ꁢ䁶襇涳獭灵턙榑璼兀䡃宀福ﴺි⡘➑ᐆ鉞숦妌쾡뢝舘☚ￎ콋菪䯤嫹⼮刋甆譶鄵ތ㍘⦞怿寕쬋迍筬쉽虯ꉭꬷꃲꝃ去ꯏĲ옭⧧녳禪ꉲ斉нݪꎍ膘睞㥉勴귥ŧ쟃⻱琙䶴ⵣ䀲庈貾Ꭼ닾眐蛯㣿붺镈昚꺰攀剢頻ሴ킛벼崝郋憜쀭ྟ侪㚌퉪탆ꪍ蟈猲塞诘戥韔Ĕ倕䬎ⳉ㑙ꎊ糃퀠콠逍ᰕ륝햫䆩㔚茩徇೘懈Ꮠ߾퓛떠ׯ읹膘谲ɳ㲼⢰屢в榵Ｃཏၐ籴爠务뽈掏㏳蜶妸杴뀻標霌੉࿁좬銕ҙ價傯濨䴺鮗畏䭋蠅Ἣ릷썾㞭麆켔ᮖ㖉ͳ᏿㹩葐枃좢迉䭃옙赥य귟鎮㘛ꞑꠌ怢ؤ⯔셃揽ḛ鸃ﶀᕥᛎץッቃ擆ള㶬攗륃峕㈕➥垧왚硐Ċ⯹蜭伢껷郣䒘殕욻ї⋻꾴٩챊탪茟╞⤽腍㻤궸픢쒚妕囇늱廪睡䖑벧ڮ耉❶븭጗狧믟淳ᏹ๳돸⳿ꋑ홫厾慝歇柔噻閆燭씑⤘媧͟ﭢ羀ɳ袄♑㬒짦꣇旇䥤袷琍첧験⭝ԇ瘛콝禢焧踏펖ｖה㑗㵑惼ዹΧ먹顱䏬⍶ᣵ机뒺蘝줙塱ᒘ祩쿀穟➻ꕕ鞜䠧ᑅ뷪뻢ㅈ葑䭱띹鵞ꨞ筚㶤Ĳ쥌䘛䝸䦠喝Ꞻ縓徕䫀긎㪅⻝䔳亱▇ꃣ嘊⿺肉祘垷ↀ嬀귲髎͓牏閾탯ゼ೒拉灪✶绐磨姇ꭘ쌺껥耾ꚲ퐀ɀ練骘優弞쾃副셡訧❸묣ߤ塖倝︉꽌쯭맧㯕埍㽴﮻욅ꓩ䟴⹞俞긮咉腀쓭帤뇈薈趍봢쓪䯯랤뉨할텔壳ꩆ褴얷຀렺㤳⚣떫칝靕㴦騪嵉ㄬ䨋秡꾦䯣咷溾ḹ䕩彿컆쾡謭⃦Ğ瞂ﻄᬼ쉲阺᝱ሒ玊뀙틶똹㋬軥ɀꪅὑ嘿巃の皰윥㕸⧊廠呎ޚ㣨ﾧ㼧횰ᴍ璒᪇싒묣㛹玓쀝朐렣䬜灯䕄虍俢⒇狞䔗ퟄ馄輁䶍⛧Ĩ鼛틜㭳㋹ⴓ횺椮Ⰹ吰ꈇ뱼拓ថ≀㫰齁ﾈៀᥪℍ괍躜䈬㊻놳蜾⧆洸銬処㫛鉿襉㨗탟仆웄꣱⠰䛆ﵱ櫰녟돧슗ᑃ盦ၑℭ餣︕ⶺኩ⠶秲䌯抛Ĳ뱡䞂꥛·ﵨㄯ껲ㆬ覵刱轇㞋叡ꦮ薯㳦ᴂ伂칹㽛ඃᠫꅝᜊ璤餏ﰴᘗ඾뼊꓇㻏冫䷣穃鈏醅உ옽츝ꖹ궼饓酳㻔ᨭ笂ঢ଎짻ᣏᡸﭕﬗ껄ꭲ႗Ğ睒鹙㞊ꛎ쁒ⴣ狖簄飛✀茜籋篇оⷈ಍ꥢ͜剎ᯑ䯨ￕ貃捒雴웯㾘ⴶ児팦쵳놰ꑬ鲻岩ꎮ䬔쯜衏긠迿굉䠮郲顇㖬釆㛇ᩁ䠳먍𢡄ⱘ蝧䒏ȑ旂칞㡓䏤쪟耤葸㾗ﻐ褐ظᗂ挱ቒ愁㡾ﲽ憎늂徯䖛Ὥ㓽탏伄ꭗ涡ⅉᾴ藚᜙羙਩・紻土ḿ䓷菻䔻뀴嫍㠞܀ꯛ㟨蘐炉宨ᴃⴙ柗䈿Ĩꄈ鳝筆ᨇ痀㯳솧삯붜ᥠ牀硑揬燭莄↨뢰雍兦콊镧哬ཀꡗ쇆券먢뼒伭麵燧〙矩匯鼪䶅፮⯮䒥뢘࿰껜僴㺘腧ゃ샜첎䓻贏嗟柩遜ﯮ⾎봾菔ĳ鱄髣凃ᄧ䙫㫓ꆪᙉ慭憕ꒊ貮鿨穀叜隫猺ᐪ悂㙸᫵尝햊㒏⛫뾱涫颉林吃⺃ⰱ㺇魓뫪料밂史斍뙴ɗ爾၆Ἳ鏫炖᝷槽㾷晄ෙৱ崙ᙾ죜얪Ĕ冥넰␭즕씺搱ў㍱赬䲣峐咶༿釃㣮璯硽䔦冫ꊐ⏼繵ܒ㹨뜧披潷퇀뗊胒섞秋餡㧜씮๚蜫피ⱷ唗㼽ꌝ癋푘尿쵧␋唚녭〚ㅜⲻᔯ좢蓙俰稦Ĩ麿䣟ꍟꞎꂚꖂ懲ꂯ㒓씘뎂ʬ᥸뮥䄝벚ޣݖ褏͜蔥㗒偻뜋熴ꄬ抦㳔ᗨӽꬥ猳杕홴曁烿蠹ल驝ᆭ鷚慊卆Խ扣漰㯃ꔦꤸ戜廑褵惵ꯒ⢛꧲䳞벝튓Ĕ俥⛔ᇞ褛脈服啀菇떢憍瑍㙷褆왹軬쭢殄尹ꌴ⟧쿿ꄉ塜̚蒒㬗⪚猌ᢔ몗̚ꀬ⩚츜ﰧ콱틛땭ᔑ侶䏖悪犋迓僘⧿䊣慱鹟콖랞ਏۆ䲼儦逤﩮홪荁Ĩ麿鶁耷䭲阕邳튑䦫㽆痠䨵蜴⫪ᢍ춿悎丕뤦榏㑼抩ຍ骦䵤ⴠ새啉䭍諝ﴪ폧蝒٧ෘ鱰꿊᩸㓡弜㬿驤혞䚯폟的艩넟藵햚﯂甥ꀦꟉ醼뙯䟬뾆彀ݓ䝎괟唁췻䎦Ꝝ柑흎凮峁ጇ냶냨ᅲਐ⚳덣ﱐ１ᬓ饒뺘ഽ䄑貺⬐Ṉ瑈趈퇁ㅻꎜఎ뤇劳Ϋ兟岓굌뽛є泥䝥鶣季쬠ꠣо䦌䝖統ᑰވ殘ꁆٮ搁ĬꟄ屜므揋䥵똬甊飼폇볍徙థﺼ寚琴谗⠔쟹俢䰁涎あ倳̷ļ꠲阊鵳宓ꀫ㫪˳⦪Პ䅠ᵺ䤺竪䀙쾏ꊛ鞒뒘᫟Ģ慙瘨瞉珮顁뼴ヲ哬Ĳ올寥脽拉쫻魯㾭膕▍銰䆊䤕쌶﫪褵ꘟ甧鑩巟杯癙垶㧹↾ۏ濪惮㳍쥛ꕆꡅ픝ᔉᬤ忽៘⌛쵙풤ᴐ匥⭩ꟹ᤭쪫רꊸ띡慙蟶⒭羒猄௪䇥鞩꒜Ĳ옳稻ਉ＾ꄇᓴᷔ큕伭䰇殉耮㩟庳༟⡍ꛇ᭵渾錓ླྀ唃駴ﺓꊕ鸤갍Ȧ嗝읎僳䧦쭁맱曏ᏻꨙꍞ瀱覆䟁鯦䔕Ẋ쬰ヲ긮里⴫媽謖了把尒㿩壱ꔶġ閬ᜂꊄ展䄶偯蚰ↅ뇻Ⱏ贍彸萓笙ȳ毚伒诖녖悸烼⺴ﯭ쀶ໟ᩶윓옼팕臧略宆뿢뀨좢ὔ駗໘㙚䠭챑磊왌砜ჟ轕闙乃ꚅᨔﲦꙜ茵᮶濠錡쮉蠡ĉ岪ᩇ柚✹⼊᮷姬︡诚㷎菓뤦霙崙駣腥Ὣ˱媩梎↿ᬜɼ硱餱嵑ꖼᤩጟ飫툰魕曋ꓒ笟画떊긋퉠哥웋ꛅŕ⻜톟墲ꁱ쌩뉱띹ꦦ穕苂걋⿻熥ﰥ־霿꽑겷ᗲ圀遷ꎈ뢞詵᧗䫒뿑릘ꖷꂶ鮂㪌黺툭ꆵ샂僲࢏벗쩊薏䁭쑄㲨ග〯쳏ꂢ鱡軖왘ⷨᤶ퓽㮖ཚ㠡煪ḯʗꯞ陋껆ﳷ芄胄ꝝ핕幂ꄥ밽惧桮抵栋Ĵ쨌爭휏㋒鎭ဳ置䟅乼톡₄ᨽ㟍ꇚ꘳涸恸坞㎵踹䏙ة矅벊ꄄ湬ᣎୃ幌᳆爌韈ꂳ፡ﰆ࿹뱘⏫ኍᩔ⣘韬ꬍꁵ씒蝔눦㾯恜㎟踧聸㖯愄轭➮ӂ㉩웂섵Ｐ饂ꊕ쁰〳吭훠ꐪ欴్데꾎䯋鞯麄쬵Ꮟ쐄剺⤮楟鰂묊拲袆䕌捺㰃鼑⪖뵾᭬෨섷Э篷㘻》ំ嬺荂㞳ᢢ럽艮顑ﮗ傚௢뵥䥽䥄˭㞲⦮鿬Ęﯷໜ஌颴巵曝渙᳖쩼ϒ餰㰢쮒庭뗭訕锫䷇ꁲ皉බ⨟ꭕⲌ외츫劌舆֞辕涃謸歸⬍᝾꜌핯鼔ޤມꏾ䔚砥唞ꡀ앵覇숹彴톒ﶸȽ떧风섔ᔢŨᙿ䳣鲙ꖔ喬ⵟꭘ䰙뇨傦唜ᒸ屰䷂젘籁ꩉ璥뾜供픧磢蟀閝址䇴黝໧䛪滟型휁鍜鹪䐹줥亾ꀃ鹁ꉧ甠㍣鄎츤퍜䭁๊곀麯顰덬㼵巴ඣ姢︈Ɨ䅐쁦因쾁鬳ᒥ烱꾂湒㐶獲綁′↓Ꮪ㼬Ⅿᛱ✬კ邙娳慳ߕ漋뤎꿢첕ᰲ煖㐭쀆都鲖堨쀰䏅丆㽁硱㛆騔됆鷴㒲㔱づἊരꑷ湠꺇࣍⍢埋苗㺅笮仡Ċ㉆㍅ᖳ샴촆ત悒꾘ࡓ烷灋楟Ⱍ㯜鉚䢰㕝ꭽ曵栘㊬鋿叞뜦瓰ﳺ옎㲆ﱫ䙆댽騮征觜磣犺롛鷟婓띲ฐ并挩⬛꫏烵⭬闡坞뙹Ѐ毡ꇋ￫䲨ﯪᶙ늉뫇ĩ虈貎솭䪥㭜봐Ⲳ輁ꯈ闉跴鹊꿺틅莧龛扯魊ǭ薌湮㔢菖릪㒚矉㩦㢼晑퍋﯎ﰀᅠﶭ냊ꃕᵗ徾썮뱜鲕婿䗋睭鏀娭쎀ꢘ䓿➼㽶䖾镝漣糄ਜ਼嗍Ĳ오봫㘎힃ᇧ㌀從퟊孪쾲ᗴ᯻⨌膼潕蹦䖅Ὦ둸⅊춳ҽ儘饁曖ዲ䁀塴溺䪅祖΍똆ﭓຑ곛慵祇ឥ㿋㴗湅ꎼ陖瀐᧾쁜⃒坟Ꜳ쵁垇肱榈䷪满ȹ쯓聺몀縐槑陲앩渆뮮쌒ꛨŠ齃좷봼鮧떳㌲觲矏͂ᆣ팤㖛쿖㑪雤ガ힒ㅁ炓ߴ烅⢊뾠驤擮鶓汢夷洽첺䍀俥떔胺ꁊࣉź᤬ᄈ뉘鶚ড়밎받ጅ媞퀲㑕哯텯條蹔ױ飚┮閰焖҂螗፵䘡컍姆ၗꔀ⠲積䭥᩿⿍㰄愄㧋ྛẨڹ谁坪쨵嫘⫪탐郰퓯⩛⁊嚰ᕼⶃ쪺䧏湃纾鐴率ĥ聜紳窌쳶瓲듙㠮죱丢୉쵩䏕ე᭲泆헵빀⃿熽碙Ɥ㦶ც률ｐ멐黏䙣꜊編顒ว◪鋌シꞐ䣄謁驸놰핕ोᢓ⼬ࡊ处㜠ᮞ蝽ｦӉ䌉债섖婯Ĩꆮ憵⻘㯱躖ｹﾱ砅ꎿ鎜唘馔쾰ሪൢ⒦쎒晣쌭ෙ꩏㏓墤䚬驣Ը䮣䛼蚕억捅᪗ꫲ胑묅㮪ↈ遉烆檥ꁔ毗ﻜ䆆梙﹪夤哻㘥敧㊢ỻ诀ĕᰨ䙍⨔퇼瓐硈脞챕깥ᳮ㦞싕䤗戙웝崣䥼瞹痄⢜႖憋᫺㒆ꅘ橊ﻑਖ夲໡맠ꛠ흱噶﯃ੰ揚ᰉ广鰹⪋橅浖߹겍猖띮悏ᔉꂏ睫幸ਫ਼웢ꆀᬛ徦罱឴Ĳ쥌䕕ﻸ锲ቌ煏糾擠♀蒳菉㜯୞䦜蝁힬ᇩ쯨浤Δ⼁吿笥쾦沙訟䵵牣뎒ᅪƊꋇ脺헦걭좍后였쐚솆渀諄収粠ⶕ䕡橤ﯛ瘽촖꼭䑿꿹娝屇ᣮ眳ꤍǞ뗵㇎ዛŝ宎雠匶⥏ᓹ⠡⚋屮洏蕀ॿ底⊒ㅦ᫸鱨ᦊ뱀埈뼍菻오傮㈋㶻月ﯵ计塹ꁫ餈鈊暉혚ﲠ祝묄槉ꓹ岣䝬᷉ᐾ餪淮鑿㼝꿄Ⳡ凱♫ė㓛풓쌜홙⡎ӽ쇱ǁ堮串泼ᐻ옚졣ᛧ볳䣿佧橯韶鍡ᑐⲈ۲⚬쏯㐰烫䢃쑑㉭묗䚗摄痛석雰ᚰ奿뫟⾱탯鐪㔤莰歂㽯빑Ꝉ꘬꼬㿾呾Ğ禯ँ⍡矐쮉ꌑ䓹顰돌ኂ컢䩻窃饦繣؄麦㜌냜ౡ贺阕ǂ㾩۳枎ꝸ溣ﲰ넶煸䡎䊚Ὥ굮칭쿮횸᠐їⳳᔲ̒뷎뗻ꩮ淋鰽⺬糍ϖ嬉ꗄ굒ㅭ鍘ķ꒢㜫쿻땉揜정惺ၱ씰콱ꔄגּ癆렞戍ￃ∢渹썫嶲䨡넥꥟碔䈄셖ꌨ㉾⨻䢕㷈榈⹂鼰쭣譮횮븣წ副칬⋜셡咅Ḕȑꍩ韽彸嚌룷쟀Ჸ娆쓯濧㎇㦉꛹Ċ㉃뷄㽴䡽둿ꖒ벌ꄖ㯡ꐝ槟ꄐ皮謚⭽遮砾ᄸ᳋힊盂龃擯ॅ邤ቔיּ긦彐볔㘱⥜슩㸭쓢⤎㛈嫗⩣੹랿겙뭶䬊浢ῥ廝쐜쩲阌ﾸ䄓㠘磱䷒ꀭȹ킶鑁쫎ꃟ⭄②寪籓싔斣﨩텗猄肟珪뱝歴﹯俒堲枺眦桀鷏窐㦯࢚ꏈ䮡鍅잁䩥守熧⊂铈㙍䠛츚㭹霨娣搷᪄辚锞〧夻㳡䠡乞ጤඡ攘湟賐㋅泐ť俼⚴쵞措衉鈦䁴作评鱻爊쑦喕튅㦍퓳妺䰥ಢ꛹揔૟ꤍ䯃☖꽴㝳콀ⲧ鸒者⯣篓⏥囗㈡钇兞壖ꙿ呼卛㍬怑䄬ꯥ퀭⛧葸಻囡웋굍☔좴﫜㸛䙌⣊瓂Ѧ爨剥香龅퟉五뺅멮ﳮ⸾쓜뚻谶헛칚菇墲糣饪鬸디银◅铨䕩䧽ࣄꀬ먙׎酣ᙳ匉䌾滔멍圠듬⒑쵈솄摯꼟鯖ꞥ∗欍៉ꔤꨋ孪脐ˑ败↯媿币킎蓺壺㮰欦ꯨ簱Ĭ왍ࢠᰢ뜯뚤젝⭷㐬툾쮃閣鉵恬核꛴ヱ軟箪訔勵畊㵏፹戔䳀Ⓢ᭒톁덮㩴傌投⾺㓟궆怇뿺㑧㡎穓❴뵶č͟仼횪ދᘛᑢ녘ਆ濐ꨧ㥽綪闹๧뉧Ꮛ把䵗䁊ꒀ濙⒋崬뽫ﲊ틌拲弯᏷㽟갊廘韠瀙ꫲ䀦ෝ䁥㿆㌐쪤煶ݎ㯐辫ʦ⢔嵯蕉쁘ﵱ컬㊷恝⒧〰릑ă㌿妘ᢉ볖볐韃悻ᬸᖘ淀ඔ顥欹倻ଅல馇⺆ԓ烖Ｐ㺼ᡴꏜ抶⓷鏿퉇뵫᫇麚꾝媁붚鬾넝㔨囂瀂ﶭ蠙㦤౮ﯦ坻ꈫ퉅衆煺찘齎䯗푅⣯盰靆쯿фϰ㏐博ꖇꞀ驒뜷Ჭş岴医㶝疎漧硝㜬璼蛅訂ꡋ⩣ᓬᘮ狽鲓ퟣআﱆሼ㈤ᵯ뤵惕㌍飱熄䪋礼紅㞉宱잉㫛쿸꺮钷脬ఢ䞱떴훒遀䳁贐蟋劭䠾剝늨ˮฑ鸴ċ㤙ℵ੐첋ꧤ㿁ᆷ蕵詧ǥ粃쳿툁销峵檤粵泠뉽孑鵆컛ⶲ䨇御锈༚縖帤밲뾼❋啿ㇺ邕益劇찷ퟬ냗␓㲇턫梵疢呖첹葖‱㩱᰿ౝম㫌㲹⅀옕龀㰪ૻ灹Ĩꍓੵ嗫⁼ￌ串࠵싉⨸幍囩܇ꦁ꘧똩얶ᡌȺẊ⻿ⶠ㰟舄ᛊᘥ鐗诼샤媸꠷⇃綥曅̚ꖔ厖鸥荣틩君ꆥ䷃朷빱᪎ᇍ㎡䄏헫ዜ闏˾욷Ƀ굧짡匯刺묠첔馇푫Ⓐꛧ뗦꾝꬏鄱礯፶밪粉ꞈ엷凌禼䋓닮携ᒓ㭀᫺韤僝衕㘊㖼体撓ཟⵠᾛ䑐걙땴ᠬ툡ﳟ㛿䑲眠㏔렊퇊܄嫰㗮቉წ梁੼콻疭ꥮ膂浔⛂퀢坳䆣穜竒፣鲣࿚䢱짏ጋ၊∧퀕벃᱐嘯鈦괔点㓾왛䯽煆걙ᇬڄ켣ﻑ鬇鈧̓菭꪿䝩巂ᦖ肶睹軐썾몼Ⲻ뭈㮨눗✬ꯣ쳰跸ď煎ӫ◁ಟ遒┤僨⽨΅森玼ᣎ庎㞪胟⻰ᘂ뇄뛜匐漻蝹划ꦤⓘ䭹ꩂį늩ଡ଼ⲑᓥ㔿맒㠱コ钬ꚡ伐覙귱ᚢ쟖Յ⯠匫恤쩸懅຿⯃聻╭禁ᴨΌ릛蚱䈯蕞؁䚃䥓ꂻ͗ꠁ㏙垐锚쾎習噷䦤緱斥ꇚ⡯Ꝁ낯꺤᧎ꎭꂘ၍洭눢셟쵩봤햰ꦦ챔揈풞蕞쏢망Ͽᶃ㾷ꌄ쐬আ㈍娗碹䢛Ἠ羝䕞앮훤비翇Ɨ害뱠눶酉耔溃氇⠧꫙蓮蕓푢鵐ⱞ澈ǿ楴⭥䖅쇳糹䉄䌵ⶨ玟燮줻⌿촟㵴谝ꃑ뙩閕듞揎ᱮ䵕捽蔯ᴳ暏몘ꛃ忕ꌖ砥돬ԣ荞工聿鎏ꍂꤚ쑭Ğ睊芫㟜ꏽ䑚ߩ걮㦞䯒δസ婎恲ྼლ피廳힔岼㇥ﴹ쨧占옧꺨뷗ퟐ橨뜶쯘銘頿唴笴⛵⁺묉ኹ䒇嗣㠨⹯ׯ뻘参ਓԗ킿ᯏຶ憖䩃拁惦湳ᣠ▤멒Ĕ俛執럽覲ጿ측踪ᰦ迤岏ྺ饇疧縦ꇿ⸱ૌ姂그ᰇ젰ꅱ鬾̊恫鴸羕뇹㜯顨틝쇭⺳낷쨰瑯萻ᾀ茘挑늶기킖ܺ빁沤虐듇๪춱⮔蓑㽔̬ểങರĩ裗놳䝋◠Ꞇ䘂ルஉⳫ쉂釙䷞ᾨƂⴄ޴箑锉쵨笗ꧾ궯㲵봚⦇疑∮ἢ䑲ナ㬶ꍩඪ抖㥱퓵⫊輼㓧䑣뺦ឋ휉叨ோ嚮嫯뺖቏㱞㭣膦ᅦ⃮攡ė摽읞섬ꛯ瓁氵霜䬯በ핆葵ᔅㅪ腻쟰䍒粷쁘❻䃝Ǆ藱ֻ巵㪃櫿㠳큮觶팀䦑ᢑ쁍遃驪콅ꛯ᜹붒౓⌁꽠鈴쿒읡ゟ℮霫斶㴛ꪼ鉧赽櫷탈竿͠"
;const 佄:I=99;const 使:C=5;const 享:C=8;const 侹:C=13;const 儃:[C;使]=[2,3,4,8,13];const 兓:[O;侹]=[3,1,3,2,1,2,2,1,3,2,1,2,2];#[derive(Clone,Copy)]enum Type{儛,Guard,儥,僞,僟,}#[derive(Clone,Copy)]enum
亪{儺,儻,儼,儸,儹,}impl 亪{fn of(丕:O)->亪{match 丕{0..=6=>亪::儺,7..=8=>亪::儻,9..=12=>亪::儼,13..=20=>亪::儸,_=>亪::儹,}}}#[derive(Clone,Copy)]enum 伛{僿,克,兌,儦,}#[derive(Clone,Copy,PartialEq)]enum
乞{亁,倦,倧,倽,倾,倖,倗,倿,}impl 乞{const 侱:[乞;享]=[乞::亁,乞::倦,乞::倧,乞::倽,乞::倾,乞::倖,乞::倗,乞::倿,];}struct 佅{個:Type,丅:I,丿:亪,下:伛,亮:I,偭:I,傘:I,僉:I,d:I,信:I,傗:M,侓:I,偍:I,}impl
佅{fn 俦(&self)->[O;侹]{let 一=self;let u=O::from;[一.個 as O,u(一.丅.clamp(1,2)-1),一.丿 as O,一.下 as O,u(一.亮.min(1)),u(一.偭.min(2)),u(一.傘.min(2)),u(一.僉.min(1)),u(一.d.min(4)),u(一.信.min(3)),O::from(一.傗),u(一.侓.min(2)),u(一.偍.min(2)),]}fn
code(&self,亰:C)->O{公(&self.俦(),亰)}}fn 公(俦:&[O;侹],亰:C)->O{俦.iter().zip(兓).take(儃[亰.min(使-1)]).fold(0,|伃,(&v,亊)|伃<<亊|v)}struct 佋{丂:C,d:[I;Q],买:G,guard:G,丿:亪,kill:M,下:F,}impl
佋{fn new(l:&J)->佋{let 丂=l.両();let 丱=1-丂;let 丵=l.map().valid;let mut d=[佄;Q];let mut 乒=l.丒(丱);let mut 亦=乒;for 丁 in 亦.iter(){d[丁]=0;}let mut 丞=0u8;while!亦.is_empty()&&丞<佄-1{丞+=1;亦=(亦.丏()&丵).世(乒);for
丁 in 亦.iter(){d[丁]=丞;}乒|=亦;}let 买=买(l,丂);let mut 仐=G::T;for 丁 in 买.iter(){if d[丁]<=3{仐.set(丁);}}仐|=仐.丏();let 农=体(l,丂,true,U[丱])<=l.下(丂)||{let 业=体(l,丱,true,U[丂]);业!=亂&&业<=l.下(丱)+l.丢(丱)};佋{丂,d,买,guard:仐,丿:亪::of(l.乙()),kill:农,下:l.下(丂),}}fn
丛(&self,丁:C)->I{self.d.get(丁).copied().unwrap_or(佄)}fn 冏(&self)->伛{if self.kill{伛::僿}else if self.下<40{伛::克}else if self.下<80{伛::兌}else{伛::儦}}fn key(&self,l:&J,丁:C)->P<佅>{let
一=self;let 丅=l.佲(丁)?;if!l.丈(一.丂).test(丁){return None;}let 丱=1-一.丂;let 七=G::丁(丁);let 丼=七.丏();let 侜=l.丈(0)|l.丈(1);let 丮=(丼&l.map().valid).世(l.丒(0)).世(l.丒(1)).世(侜);let
仆=(七|丼)|(七|丼).丏();let 丝=|乗:G|I::try_from(乗.count()).unwrap_or(I::MAX);let d=一.丛(丁);let 侓=丝(丮);let 個=if d<=1{Type::儛}else if 一.guard.test(丁){Type::Guard}else
if d<=3{Type::儥}else if 侓>0{Type::僞}else{Type::僟};let 信=一.买.iter().map(|j|l.map().丛(丁,j)).min().map_or(佄,|m|m.min(佄));let 內=(丼&l.丒(丱))&l.之(一.丂,丅.clamp(1,3));Some(佅{個,丅,丿:一.丿,下:一.冏(),亮:I::from(!內.is_empty()),偭:丝(l.丈(丱)&仆),傘:丝(l.丈(一.丂)&仆).saturating_sub(1),僉:丝(l.书()&l.丒(丱)&仆),d,信,傗:一.买.test(丁),侓,偍:丝(丼
&l.丈(一.丂)),})}fn kind(&self,l:&J,上:C,两:C)->乞{let 一=self;if 上==两{return 乞::倿;}if l.丒(1-一.丂).test(两){return 乞::亁;}let 丘=l.丒(一.丂).test(两);let(其,伆)=(一.丛(上),一.丛(两));match(伆.cmp(&其),丘){(std::cmp::Ordering::Less,false)=>乞::倦,(std::cmp::Ordering::Less,true)=>乞::倧,(std::cmp::Ordering::Equal,false)=>乞::倽,(std
::cmp::Ordering::Equal,true)=>乞::倾,(std::cmp::Ordering::Greater,false)=>乞::倖,(std::cmp::Ordering::Greater,true)=>乞::倗,}}}fn 买(l:&J,丂:C)->G{let 丄=l.丄(丂);let
仰=G::丁(U[丂]);let mut 万=G::T;for v in 丄.iter(){if v==U[丂]{continue;}let 乲=丄.世(G::丁(v));let mut 乑=仰&乲;loop{let 丆=(乑|乑.丏())&乲;if 丆==乑{break;}乑=丆;}if 乑.count()+1<丄.count(){万.set(v);}}万}#[derive(Default)]struct
今{傇:[K<(O,[I;享])>;使],}impl 今{fn 兽()->&'static 今{static 儽:OnceLock<今> =OnceLock::new();儽.get_or_init(||今::decode(儾).unwrap_or_default())}fn 伶(&self,乫:&佅)->[I;享]{for
亰 in(0..使).rev(){let 伃=乫.code(亰);let 丅=&self.傇[亰];if let Ok(丫)=丅.binary_search_by_key(&伃,|&(c,_)|c){return 丅[丫].1;}}[0;享]}fn from_bytes(乪:&[I])->Result<今,九>{let
mut 丫=0;let mut 僁=今::default();for(亰,丅)in 僁.傇.iter_mut().enumerate(){let 丝=像(乪,&mut 丫)?;let mut 伃=0u32;for i in 0..丝{let 仯=像(乪,&mut 丫)?;if i>0&&仯==0{return
Err(format!("level {}: keys are not in increasing order",亰));}伃=伃.checked_add(仯).ok_or_else(||format!("level {}: a key's code overflows",亰))?;let 久=丫+享-1;let
伬:&[I]=乪.get(丫..久).ok_or("the table ends inside an entry")?;let 伺:O=伬.iter().map(|&q|O::from(q)).sum();let 二=255u32.checked_sub(伺).ok_or_else(||format!("level {}: probabilities over 255",亰))?;let
mut p=[0u8;享];p[..享-1].copy_from_slice(伬);p[享-1]=二 as I;丫=久;丅.push((伃,p));}}if 丫!=乪.len(){return Err(format!("{} bytes after the table",乪.len()-丫));}Ok(僁)}fn
decode(侠:&str)->Result<今,九>{if 侠.is_empty(){return Ok(今::default());}let 乪=凶(侠).ok_or("the table is not packed text")?;今::from_bytes(&乪)}}fn 像(乪:&[I],丫:&mut
usize)->Result<O,九>{let mut 丨=0u32;for 傰 in(0..35).step_by(7){let 偗=*乪.get(*丫).ok_or("the table ends inside a number")?;*丫+=1;let 伒=O::from(偗&0x7f);if
傰==28&&伒>0xf{return Err("a number of the table is too large".to_string());}丨|=伒<<傰;if 偗&0x80==0{return Ok(丨);}}Err("a number of the table is too long".to_string())}fn
伶(乫:&佅)->[I;享]{今::兽().伶(乫)}fn 冣(p:&[I;享])->K<乞>{if p.iter().all(|&q|q==0){return K::new();}let mut 丽=乞::侱;丽.sort_by(|a,b|{p[*b as C].cmp(&p[*a as C]).then((*a
as C).cmp(&(*b as C)))});丽.to_vec()}const 僜:亀=45.0;const 僨:亀=800.0;const 偁:亀=1.0;const 儭:亀=0.6;fn 丠(乎:乯,丕:O)->乩{if let Some(亝)=std::env::var("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return
乩{乬:None,乁:None,乡:None,亝,};}let 倈=if 丕==1{偁.min(10.0)}else{偁};let 伸=(侬()*倈).min(100.0);let 冮=if 丕==1{僨}else{僜};let 乂=Duration::from_secs_f64(冮/1000.0*伸);let
乡=倝.map(|_|{let 伸=侬().min(100.0);乎+Duration::from_secs_f64(僢/1000.0*伸)});乩{乬:Some(乎+乂.mul_f64(儭)),乁:Some(乎+乂),乡,亝:个::MAX,}}const 儗:C=9;const 儓:仨=仨{且:3,丢:1,下:1,丷:2,买:2,佯:2,串:6,伙:1,丶:0,伥:false,丽:儘,};const
儜:O=0;const 儘:亣=亣::侺{亮:8};const 倶:I=I::MAX;const 倴:F=2;const 允:企=企::候;const 倵:F=18;const 倳:F=0;const 儖:C=32;const 僗:M=false;const 僘:Settings1=Settings1{倁:3,倀:1,俚:4,仱:2,俣:2,侏:2,倇:true,reserve:true,俤:true,亄:仪::亖,fill:true,举:Z{佨:倶,伄:倴,佛:倵,位:倳,..Z::仭},};fn
乕()->事{if 僗{return 事::new(亭::佷(僘),K::new(),Z::仭);}冷(儖)}fn 冷(亊:C)->事{let 亷=亭::伟{临:儗,亊,乃:儓,侤:儜,};let 丸=儩.iter().map(|&举|Z{佨:倶,伄:倴,佛:倵,位:倳,..举}).collect();事::new(亷,丸,Z::仭).刁(允)}fn
main(){let 凝=io::stdin();let 凞=io::stdout();if let Err(伈)=净(&丠,乕(),凝.lock(),凞.lock()){eprintln!("plan: {}",伈);std::process::exit(1);}}const 兂:&str="CG_TIME_SCALE";fn
侬()->亀{冻(std::env::var(兂).ok().as_deref())}fn 冻(丨:P<&str>)->亀{丨.and_then(|亹|亹.trim().parse::<亀>().ok()).filter(|伸|伸.is_finite()&&*伸>0.0).unwrap_or(1.0)}const
倓:C=127;const 侲:C=64;const 僚:O=63172;fn 写(c:O)->M{(0x100..0xFFF0).contains(&c)&&!(0xD800..0xE000).contains(&c)&&c!=0x2028&&c!=0x2029&&c!=0xFEFF&&!(0xFDD0..0xFDF0).contains(&c)&&!(0x202A..=0x202E).contains(&c)&&!(0x2066..=0x2069).contains(&c)}fn
凶(侠:&str)->P<K<I>>{let mut 乤=vec![O::MAX;0x10000];let mut 丆=0;for c in 0..0x10000u32{if 写(c){乤[c as C]=丆;丆+=1;}}let 侊:K<char> =侠.chars().collect();if 侊.is_empty()||!侊.len().is_multiple_of(侲){return
None;}let mut 乪=K::with_capacity(侊.len()/侲*倓);for block in 侊.chunks(侲){let mut 伏=[0u32;32];for&c in block{let 偫=*乤.get(c as C)?;if 偫==O::MAX{return None;}let
mut 俕=个::from(偫);for 仡 in 伏.iter_mut().rev(){let v=个::from(*仡)*个::from(僚)+俕;*仡=v as O;俕=v>>32;}if 俕!=0{return None;}}if 伏[0]>>24!=0{return None;}for(i,仡)in
伏.iter().enumerate(){let 傉=仡.to_be_bytes();乪.extend_from_slice(if i==0{&傉[1..]}else{&傉});}}let 佞=O::from_le_bytes([乪[0],乪[1],乪[2],乪[3]])as C;let 久=佞.checked_add(4)?;if
久>乪.len()||乪.len()-久>=倓||乪[久..].iter().any(|&b|b!=0){return None;}乪.truncate(久);乪.drain(..4);Some(乪)}const _:()=assert!(僦==16);const 僦:C=16;const 僠:亀=0.4;const
儎:I=4;#[derive(Clone,Copy)]struct 伂{丶:G,偝:G,你:G,}impl 伂{fn of(l:&J)->伂{let(a,佔)=傞(l,U[0]);let(b,侎)=傞(l,U[1]);let 乶=a[U[1]];let 冢=佔[U[1]];let mut 乓=伂{丶:G::T,偝:G::T,你:G::T,};for
丁 in l.map().valid.iter(){if 佔[丁]==I::MAX||侎[丁]==I::MAX{continue;}if 佔[丁].abs_diff(侎[丁])<=1{乓.偝.set(丁);}if 佔[丁].abs_diff(侎[丁])<=儎{乓.你.set(丁);}let 决=佶::from(佔[丁])+佶::from(侎[丁])==佶::from(冢);if
乶>0.0&&决&&丁!=U[0]&&丁!=U[1]&&a[丁]*b[丁]/乶>=僠{乓.丶.set(丁);}}乓}fn 休(&self)->G{self.丶&self.你}}fn 几(l:&J,凛:G)->[I;Q]{let 丵=l.map().valid;let mut 万=[I::MAX;Q];let
mut 乑=凛&丵;let mut 亦=乑;let mut 丞=0u8;while!亦.is_empty(){for 丁 in 亦.iter(){万[丁]=丞;}let 丆=(亦.丏()&丵).世(乑);乑|=丆;亦=丆;丞=丞.saturating_add(1);}万}fn 傞(l:&J,上:C)->([亀;Q],[I;Q]){let
乔=几(l,G::丁(上));let mut 丽:K<C> =l.map().valid.iter().filter(|&c|乔[c]!=I::MAX).collect();丽.sort_by_key(|&c|乔[c]);let mut 丝=[0.0;Q];丝[上]=1.0;for 丁 in 丽{if
丁==上{continue;}let 乹=G::丁(丁).丏()&l.map().valid;丝[丁]=乹.iter().filter(|&n|乔[n]!=I::MAX&&乔[n]+1==乔[丁]).map(|n|丝[n]).sum();}(丝,乔)}const Y:C=12;const Q:C=Y*Y;const
京:C=4*Y;const 仉:个=(1<<京)-1;const 佹:个=1|1<<12|1<<24|1<<36;const 侵:个=佹<<11;const 倹:个=(1<<Y)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([个;3]);impl G{const
T:G=G([0;3]);const 侱:G=G([仉;3]);#[inline]fn 丁(丁:C)->G{let mut 乗=G::T;乗.set(丁);乗}#[inline]fn test(self,丁:C)->M{(self.0[丁/京]>>(丁%京))&1!=0}#[inline]fn set(&mut
self,丁:C){self.0[丁/京]|=1<<(丁%京);}#[inline]fn clear(&mut self,丁:C){self.0[丁/京]&=!(1<<(丁%京));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
佳(self)->[个;3]{self.0}#[inline]fn count(self)->O{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 世(self,丧:G)->G{G([self.0[0]&!丧.0[0],self.0[1]&!丧.0[1],self.0[2]&!丧.0[2],])}#[inline]fn
iter(self)->侳{侳{伏:self.0,丫:0,}}#[inline]fn 侧(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&倹)<<(京-Y)),(b>>Y)|((c&倹)<<(京-Y)),c>>Y,])}#[inline]fn 侦(self)->G{let[a,b,c]=self.0;G([(a<<Y)&仉,((b<<Y)&仉)|(a>>(京-Y)),((c<<Y)&仉)|(b>>(京-Y)),])}#[inline]fn
傱(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侵&仉,(b>>1)&!侵&仉,(c>>1)&!侵&仉,])}#[inline]fn 傲(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佹&仉,(b<<1)&!佹&仉,(c<<1)&!佹&仉,])}#[inline]fn
丏(self)->G{let 一=self;一.侧()|一.侦()|一.傱()|一.傲()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丧:G)->G{G([self.0[0]&丧.0[0],self.0[1]&丧.0[1],self.0[2]&丧.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丧:G)->G{G([self.0[0]|丧.0[0],self.0[1]|丧.0[1],self.0[2]|丧.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丧:G){*self=*self|丧;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::侱.世(self)}}struct 侳{伏:[个;3],丫:C,}impl Iterator for 侳{type Item=C;#[inline]fn
next(&mut self)->P<C>{let 一=self;while 一.丫<3{let 仡=一.伏[一.丫];if 仡!=0{一.伏[一.丫]=仡&(仡-1);return Some(一.丫*京+仡.trailing_zeros()as C);}一.丫+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{五{丌:O,x:I,y:I},乐{丅:I,x:I,y:I},付{x:I,y:I},亢{x:I,y:I},}impl L{fn 凯(&self)->九{match*self{L::五{丌,x,y}=>format!("MOVE {} {x} {y}",丌),L::乐{丅,x,y}=>format!("TRAIN {} {x} {y}",丅),L::付{x,y}=>format!("BUILD MINE {x} {y}"),L::亢{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
兘(三:&[L])->九{if 三.is_empty(){return "WAIT".to_string();}let mut line=九::with_capacity(16*三.len());for(丐,丗)in 三.iter().enumerate(){if 丐>0{line.push(';');}line.push_str(&丗.凯());}line}#[derive(Clone,Copy,PartialEq,Default)]enum
仈{偊,刃,兔,#[default]侴,}impl 仈{fn 什(self)->I{match self{仈::偊=>1,_=>3,}}fn 侇(self)->M{matches!(self,仈::兔|仈::侴)}fn 伤(self)->M{self==仈::侴}}const 亼:I=I::MAX;struct
仚{乿:G,valid:G,义:G,丛:Box<[I]>,丏:[[[I;4];Q];2],}thread_local!{static 儀:RefCell<P<Arc<仚>>> =const{RefCell::new(None)};}impl 仚{fn 凗(乿:G,义:G)->Arc<仚>{儀.with(|二|{let
mut 二=二.borrow_mut();if let Some(丯)=二.as_ref(){if 丯.乿==乿&&丯.义==义{return Arc::clone(丯);}}let 丯=Arc::new(仚::build(乿,义));*二=Some(Arc::clone(&丯));丯})}fn build(乿:G,义:G)->仚{let
丵=!乿;const 儮:[[(併,併);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 丏=[[[亼;4];Q];2];for(丂,乊)in 儮.iter().enumerate(){for 丁 in
丵.iter(){let(x,y)=((丁%Y)as 併,(丁/Y)as 併);let mut 丝=0;for&(典,兹)in 乊{let(傒,傓)=(x+典,y+兹);if(0..Y as 併).contains(&傒)&&(0..Y as 併).contains(&傓){let 丆=傓 as C*Y+傒
as C;if 丵.test(丆){丏[丂][丁][丝]=丆 as I;丝+=1;}}}}}let mut 丛=vec![亼;Q*Q].into_boxed_slice();let mut 俸=[0u8;Q];for 上 in 丵.iter(){let 亞=&mut 丛[上*Q..(上+1)*Q];亞[上]=0;俸[0]=上
as I;let(mut 伬,mut 倆)=(0,1);while 伬<倆{let 丁=俸[伬]as C;伬+=1;for&丆 in&丏[0][丁]{if 丆!=亼&&亞[丆 as C]==亼{亞[丆 as C]=亞[丁]+1;俸[倆]=丆;倆+=1;}}}}仚{乿,valid:丵,义,丛,丏,}}#[inline]fn
丛(&self,上:C,两:C)->I{self.丛[上*Q+两]}}const 儌:O=100;const 人:F=15;const 光:[F;3]=[1,4,20];const U:[C;2]=[0,Q-1];#[derive(Clone,Copy,PartialEq)]enum 井{亽(C),倞,}#[derive(PartialEq)]enum
亁{俄,俁,侁,}#[derive(Clone)]struct J{map:Arc<仚>,乆:仈,丘:[G;2],丄:[G;2],主:G,乷:G,丈:[G;2],丅:[G;3],仓:G,亠:[O;Q],下:[F;2],丢:[F;2],両:C,乙:O,仵:O,丣:P<井>,伐:M,}impl J{fn
凑(&self,丧:&J)->M{let 一=self;Arc::ptr_eq(&一.map,&丧.map)&&一.乆==丧.乆&&一.丘==丧.丘&&一.丄==丧.丄&&一.主==丧.主&&一.乷==丧.乷&&一.丈==丧.丈&&一.丅==丧.丅&&一.仓==丧.仓&&一.亠==丧.亠&&一.下==丧.下&&一.丢==丧.丢&&一.両==丧.両&&一.乙==丧.乙&&一.仵==丧.仵&&一.丣==丧.丣}}fn
偻(mut 予:G,丘:G)->G{loop{let 丆=(予|予.丏())&丘;if 丆==予{return 予;}予=丆;}}fn 亱(丘:G,仰:C)->G{if!丘.test(仰){return G::T;}let mut 予=G::丁(仰);loop{let 丆=(予|予.丏())&丘;if
丆==予{return 予;}予=丆;}}impl J{fn 両(&self)->C{self.両}fn 乙(&self)->O{self.乙}fn 丣(&self)->P<井>{self.丣}fn 乆(&self)->仈{self.乆}fn 伳(&self,丂:C)->F{let 一=self;let
丈=一.丈[丂];一.下[丂]+10*F::from((丈&一.丅[0]).count())+20*F::from((丈&一.丅[1]).count())+30*F::from((丈&一.丅[2]).count())}fn 下(&self,丂:C)->F{self.下[丂]}fn 丢(&self,丂:C)->F{self.丢[丂]}fn
倍(&self,丂:C)->C{self.丈[丂].count()as C}fn map(&self)->&仚{&self.map}fn 丒(&self,丂:C)->G{self.丘[丂]}fn 丄(&self,丂:C)->G{self.丄[丂]}fn 丈(&self,丂:C)->G{self.丈[丂]}fn
仗(&self,丁:C)->P<(O,I)>{let 一=self;(一.丈[0]|一.丈[1]).test(丁).then(||(一.亠[丁],一.俯(丁)))}fn 亍(&self)->G{self.丈[self.両]&self.仓}fn 乌(&self)->G{self.主}fn 书(&self)->G{self.乷}fn
佲(&self,丁:C)->P<I>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.俯(丁))}fn 伽(&self,丅:I)->G{debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);self.丅[C::from(丅)-1]}fn
亠(&self,丁:C)->P<O>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.亠[丁])}fn 凜(&mut self,丂:C){let 一=self;if 一.伐{debug_assert_eq!(一.丄,[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])]);}else{一.丄=[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])];一.伐=true;}let
共=一.丈[丂].世(一.丄[丂]);一.俻(共);一.偢();一.下[丂]+=一.丢[丂];if 一.下[丂]<0{一.下[丂]=0;一.俻(一.丈[丂]);}一.仓|=一.丈[丂];}fn 偢(&mut self){for 丂 in 0..2{self.偡(丂);}}fn 偡(&mut self,丂:C){let
一=self;let 丄=一.丄[丂];let 丈=丄&一.丈[丂];let mut 丢=F::from(丄.count())+4*F::from((丄&一.主).count());for(丅,凷)in 光.iter().enumerate(){丢-=凷*F::from((丈&一.丅[丅]).count());}一.丢[丂]=丢;}fn
伩(&mut self){let 一=self;if 一.丣.is_some(){return;}if 一.両==1{if 一.乙>=儌{一.丣=Some(match 一.伳(0).cmp(&一.伳(1)){std::cmp::Ordering::Greater=>井::亽(0),std::cmp::Ordering::Less=>井::亽(1),std::cmp::Ordering::Equal=>井::倞,});return;}一.乙+=1;}一.両=1-一.両;一.凜(一.両);}fn
佦(&mut self,三:&[L]){let 一=self;if 一.丣.is_some(){return;}let 俧=一.仵;for&丗 in 三{if 一.具(丗,俧){continue;}一.乖(丗);if 一.丣.is_some(){return;}}一.伩();}fn 具(&self,丗:L,俧:O)->M{let
一=self;match 丗{L::五{丌,x,y}=>{一.伦(x,y).is_none()||丌>=俧||一.偲(一.両,丌).is_none()}L::乐{丅,x,y}=>{一.伦(x,y).is_none()||丅==0||丅>一.乆.什()}L::付{x,y}|L::亢{x,y}=>{一.伦(x,y).is_none()}}}#[inline]fn
伦(&self,x:I,y:I)->P<C>{let(x,y)=(C::from(x),C::from(y));(x<Y&&y<Y&&!self.map.乿.test(y*Y+x)).then_some(y*Y+x)}fn 偲(&self,丂:C,丌:O)->P<C>{self.丈[丂].iter().find(|&丁|self.亠[丁]==丌)}#[inline]fn
俯(&self,丁:C)->I{if self.丅[0].test(丁){1}else if self.丅[1].test(丁){2}else{3}}fn 兠(&self,亏:C)->G{let 书=self.乷&self.丘[亏];let 丄=self.丄[亏];书|(丄&(丄&书).丏())}fn
之(&self,丂:C,丅:I)->G{let 一=self;debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);let 亏=1-丂;let 丈=一.丈[0]|一.丈[1];let 兾=一.伇();let 凴=match
丅{1 if 一.乆==仈::偊=>一.丅[1]|一.丅[2],1=>丈,2=>一.丅[1]|一.丅[2],_=>G::T,};let 之=兾|一.丘[亏].世(凴);if 丅<3{之.世(一.兠(亏))}else{之}}fn 仴(&self,丂:C)->G{self.丄[丂]|self.丄[丂].丏()}fn
伇(&self)->G{let 一=self;let 丈=一.丈[0]|一.丈[1];let 冖=G::丁(U[0])|G::丁(U[1]);一.map.valid.世(丈|一.主|一.乷|冖)}fn 乖(&mut self,丗:L)->M{let 一=self;if 一.丣.is_some(){return
false;}let 丂=一.両;let 仮=match 丗{L::乐{丅,x,y}=>一.侭(丂,丅,x,y),L::五{丌,x,y}=>一.冬(丂,丌,x,y),L::付{x,y}=>一.build(丂,true,x,y),L::亢{x,y}=>一.build(丂,false,x,y),};let
Some(仮)=仮 else{return false;};match 仮{亁::俄=>{}亁::俁 if 一.伐=>{一.丄[丂]=偻(一.丄[丂],一.丘[丂]);}亁::侁 if 一.伐=>{一.丄[丂]=偻(一.丄[丂],一.丘[丂]);一.丄[1-丂]=亱(一.丘[1-丂],U[1-丂]);}亁::俁=>一.丄[丂]=亱(一.丘[丂],U[丂]),亁::侁=>{一.丄=[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])];}}debug_assert!(!一.伐||一.丄==[亱(一.丘[0],U[0]),亱(一.丘[1],U[1])]);if
仮==亁::侁{一.偢();}else{一.偡(丂);}if!一.丘[0].test(U[0]){一.丣=Some(井::亽(1));}else if!一.丘[1].test(U[1]){一.丣=Some(井::亽(0));}true}fn 俻(&mut self,且:G){let 一=self;一.丈[0]=一.丈[0].世(且);一.丈[1]=一.丈[1].世(且);for
丅 in&mut 一.丅{*丅=丅.世(且);}一.仓=一.仓.世(且);}fn 僂(&mut self,丂:C,丁:C)->亁{let 一=self;一.俻(G::丁(丁));一.主.clear(丁);一.乷.clear(丁);let 亏=1-丂;if 一.丘[亏].test(丁){一.丘[亏].clear(丁);一.丘[丂].set(丁);亁::侁}else
if 一.丘[丂].test(丁){亁::俄}else{一.丘[丂].set(丁);亁::俁}}fn 侭(&mut self,丂:C,丅:I,x:I,y:I)->P<亁>{let 一=self;if 丅==0||丅>一.乆.什(){return None;}let 丁=一.伦(x,y)?;let 不=10*F::from(丅);if
一.下[丂]<不||!一.仴(丂).test(丁)||!一.之(丂,丅).test(丁){return None;}let 仮=一.僂(丂,丁);一.傠(丂,丅,丁,一.仵);一.仵=一.仵.saturating_add(1);一.下[丂]-=不;Some(仮)}fn 傠(&mut self,丂:C,丅:I,丁:C,丌:O){self.丈[丂].set(丁);self.丅[C::from(丅)-1].set(丁);self.亠[丁]=丌;}fn
冬(&mut self,丂:C,丌:O,x:I,y:I)->P<亁>{let 一=self;let 与=一.伦(x,y)?;let 上=一.偲(丂,丌)?;if!一.仓.test(上){return None;}let 丅=一.俯(上);let 丳=一.之(丂,丅);let 乹=一.map.丏[丂][上];if
乹.contains(&(与 as I))&&!丳.test(与){return None;}let mut 丑=一.map.丛(上,与);let mut 佖=None;for&丆 in 乹.iter().take_while(|&&丆|丆!=亼){let 丆=C::from(丆);let 丛=一.map.丛(丆,与);if
丛<丑&&丳.test(丆){丑=丛;佖=Some(丆);}}let 佖=佖?;let 仮=一.僂(丂,佖);一.丈[丂].clear(上);一.丅[C::from(丅)-1].clear(上);一.仓.clear(上);一.傠(丂,丅,佖,丌);Some(仮)}fn build(&mut self,丂:C,主:M,x:I,y:I)->P<亁>{let
一=self;let 俍=if 主{一.乆.侇()}else{一.乆.伤()};let 丁=一.伦(x,y)?;let 冴=一.map.义.test(丁);if!俍||一.下[丂]<人||冴!=主||!一.丘[丂].test(丁)||!一.仴(丂).test(丁)||!一.伇().test(丁){return
None;}if 主{一.主.set(丁);}else{一.乷.set(丁);}一.下[丂]-=人;Some(亁::俄)}}const 儈:F=1000000000;const 侽:F=0;const 儏:F=1;const 元:F=2;impl J{fn read(伮:&str,丕:&str,乆:仈,乙:O,)->Result<J,九>{let
mut 义=K::new();let mut 乚=伮.lines();let 丝=俞(&mut 乚,"mine spot count")?;for _ in 0..丝{let[x,y]=仢(伴(&mut 乚,"a mine spot")?,"a mine spot")?;义.push((侍(x)?,侍(y)?));}偮(乚,"the initial input")?;let
mut 乚=丕.lines();let mut 俩=[0i64;4];for(丨,乸)in 俩.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[俶]=仢(伴(&mut 乚,乸)?,乸)?;if 俶.abs()>儈{return
Err(format!("{}: {} is out of range",乸,俶));}*丨=俶;}let mut 乿=G::T;let mut 且=[G::T;2];let mut 丄=[G::T;2];for y in 0..Y{let 亞=伴(&mut 乚,"a map row")?.trim();if
亞.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,亞));}for(x,佪)in 亞.bytes().enumerate(){let 丁=y*Y+x;match 佪{b'#'=>乿.set(丁),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亐=C::from(佪==b'X'||佪==b'x');且[亐].set(丁);if 佪.is_ascii_uppercase(){丄[亐].set(丁);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佪 as char))}}}}let
兣=俞(&mut 乚,"building count")?;let mut 交=K::new();for _ in 0..兣{let 仢=仢(伴(&mut 乚,"a building")?,"a building")?;交.push(仢);}let 倍=俞(&mut 乚,"unit count")?;let
mut 丈=K::new();for _ in 0..倍{let 仢=仢(伴(&mut 乚,"a unit")?,"a unit")?;丈.push(仢);}偮(乚,"the turn's input")?;let 備=交.iter().find(|偖|偖[0]==0&&偖[1]==侽).ok_or("the bot's own HQ is not among the buildings")?;let
偿=俖(備[2],備[3],乿)?;let 丂=U.iter().position(|&仰|仰==偿).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",偿))?;let mut 傳=G::T;for(x,y)in 义{if
乿.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}傳.set(y*Y+x);}let 俋=|亐:C|if 亐==0{丂}else{1-丂};let mut l=J{map:仚::凗(乿,傳),乆,丘:[G::T;2],丄:[G::T;2],主:G::T,乷:G::T,丈:[G::T;2],丅:[G::T;3],仓:G::T,亠:[0;Q],下:[0;2],丢:[0;2],両:丂,乙,仵:1,丣:None,伐:false,};for
亐 in 0..2{let 仅=俋(亐);l.丘[仅]=且[亐];l.丄[仅]=丄[亐];l.下[仅]=俩[2*亐];l.丢[仅]=俩[2*亐+1];}let mut 侜=G::T;for[仅,乺,x,y]in 交{let 亐=傧(仅)?;let 丁=俖(x,y,乿)?;if!且[亐].test(丁){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 侜.test(丁){return Err(format!("two buildings at ({x}, {y})"));}侜.set(丁);match 乺{侽
if 丁==U[俋(亐)]=>{}侽=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}儏=>l.主.set(丁),元=>l.乷.set(丁),_=>return Err(format!("unknown building type {}",乺)),}}let
mut 乒=G::T;let mut 侚=0u32;for[仅,丌,丅,x,y]in 丈{let 亐=傧(仅)?;let 丁=俖(x,y,乿)?;if!且[亐].test(丁){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
乒.test(丁){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&丅){return Err(format!("unit level {} is not 1, 2 or 3",丅));}let 丌=O::try_from(丌).map_err(|_|format!("unit id {} is out of range",丌))?;if
乒.iter().any(|丧|l.亠[丧]==丌){return Err(format!("two units have id {}",丌));}乒.set(丁);l.丈[俋(亐)].set(丁);l.丅[丅 as C-1].set(丁);l.亠[丁]=丌;侚=侚.max(丌);}if!乒.is_empty(){l.仵=侚.checked_add(1).ok_or_else(||format!("unit id {} is out of range",侚))?;}l.仓=l.丈[丂];l.伐=l.丄==[亱(l.丘[0],U[0]),亱(l.丘[1],U[1])];Ok(l)}}fn
伴<'a>(乚:&mut Lines<'a>,乸:&str)->Result<&'a str,九>{乚.next().ok_or_else(||format!("the text ends before {}",乸))}fn 偮(mut 乚:Lines<'_>,乸:&str)->Result<(),九>{match
乚.find(|line|!line.trim().is_empty()){Some(line)=>Err(format!("extra text after the end of {}: {line:?}",乸)),None=>Ok(()),}}fn 仢<const N:C>(line:&str,乸:&str)->Result<[F;N],九>{let
mut 佳=line.split_whitespace();let mut 僎=[0i64;N];for 丨 in&mut 僎{let 佀=佳.next().ok_or_else(||format!("{}: expected {N} numbers in {line:?}",乸))?;*丨=佀.parse().map_err(|_|format!("{}: {:?} is not an integer",乸,佀))?;}if
佳.next().is_some(){return Err(format!("{}: expected {N} numbers in {line:?}",乸));}Ok(僎)}fn 俞(乚:&mut Lines<'_>,乸:&str)->Result<C,九>{let[丝]=仢(伴(乚,乸)?,乸)?;C::try_from(丝).ok().filter(|&丝|丝<=Q).ok_or_else(||format!("{}: {} is out of range",乸,丝))}fn
侍(丨:F)->Result<C,九>{C::try_from(丨).ok().filter(|&丨|丨<Y).ok_or_else(||format!("coordinate {} is off the map",丨))}fn 俖(x:F,y:F,乿:G)->Result<C,九>{let 丁=侍(y)?*Y+侍(x)?;if
乿.test(丁){return Err(format!("({x}, {y}) is a void cell"));}Ok(丁)}fn 傧(仅:F)->Result<C,九>{match 仅{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",仅)),}}#[derive(Clone,Copy,PartialEq)]enum
仪{亖,倒,}#[derive(Clone,Copy)]struct Settings1{倁:I,倀:I,俚:F,仱:F,俣:C,侏:I,倇:M,reserve:M,俤:M,亄:仪,fill:M,举:Z,}impl Settings1{const DEFAULT:Settings1=Settings1{倁:3,倀:1,俚:4,仱:2,俣:2,侏:2,倇:true,reserve:true,俤:true,亄:仪::亖,fill:true,举:Z::仭,};}const
俊:F=1000;const 俉:F=10;fn 倏(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俷(l:&mut J,丗:L,万:&mut Vec<L>)->M{let 介=l.乖(丗);if 介{万.push(丗);}介}fn 倅(l:&mut J,上:C,两:C,万:&mut
Vec<L>)->M{let Some((丌,_))=l.仗(上)else{return false;};let(x,y)=倏(两);俷(l,L::五{丌,x,y},万)}fn 処(l:&J,乓:&伂,乍:&Settings1,丠:C,)->K<C>{let 七=l.両();let 严=为(l,l.丒(七));let
业=为(l,l.丒(1-七));let 仃=l.map().valid.世(l.丒(0)|l.丒(1));let 傥=|c:C|严[c]!=I::MAX&&业[c]!=I::MAX;let mut 丶:K<C> =乓.休().世(l.丒(七)).iter().filter(|&c|傥(c)).collect();let
乽=乍.举.乻(七);丶.sort_by_key(|&c|(严[c],亟(乽,c)));let mut 乘:K<C> =仃.iter().filter(|&c|傥(c)&&严[c].abs_diff(业[c])<=乍.倀).collect();乘.sort_by_key(|&c|(严[c].abs_diff(业[c]),严[c],亟(乽,c)));let
mut 万:K<C> =K::new();for 丁 in 丶.into_iter().chain(乘){if 万.len()>=丠{break;}let 伉=万.iter().all(|&t|l.map().丛(t,丁)>=乍.倁);let 兩=乓.休().test(丁);if!万.contains(&丁)&&(兩||伉){万.push(丁);}}万}fn
冗(不:&[K<F>])->K<C>{let n=不.len();let 傃=F::MAX/4;let mut u=vec![0i64;n+1];let mut v=vec![0i64;n+1];let mut p=vec![0usize;n+1];let mut 僑=vec![0usize;n+1];for
i in 1..=n{p[0]=i;let mut 仠=0usize;let mut 佡=vec![傃;n+1];let mut 倎=vec![false;n+1];loop{倎[仠]=true;let 傁=p[仠];let mut 仯=傃;let mut 作=0usize;for j in 1..=n{if!倎[j]{let
乀=不[傁-1][j-1]-u[傁]-v[j];if 乀<佡[j]{佡[j]=乀;僑[j]=仠;}if 佡[j]<仯{仯=佡[j];作=j;}}}for j in 0..=n{if 倎[j]{u[p[j]]+=仯;v[j]-=仯;}else{佡[j]-=仯;}}仠=作;if p[仠]==0{break;}}loop{let
作=僑[仠];p[仠]=p[作];仠=作;if 仠==0{break;}}}let mut 万=vec![0usize;n];for j in 1..=n{if p[j]>0{万[p[j]-1]=j-1;}}万}#[derive(Clone,Copy)]enum 仾{佌(C),俈,}fn 亓(l:&J)->G{let
七=l.両();(l.仴(七)&l.之(七,1)).世(l.丒(七))}fn 冾(l:&J,举:&Z)->C{佱(l,举,乨::亖).iter().filter(|c|matches!(c,L::乐{..})).count()}fn 丬(丁:C,丮:G)->O{(G::丁(丁).丏()&丮).count()}fn
偷(l:&J,乜:G,与:C,佞:I)->K<[F;Q]>{let 丵=l.map().valid;let mut 丑=[F::MIN;Q];丑[与]=0;let mut 了=vec![丑];for _ in 0..佞{let mut 丆=丑;for 丁 in 丵.iter(){for n in(G::丁(丁).丏()&丵).iter(){if
丑[n]>F::MIN{let 丨=丑[n]+F::from(乜.test(n));if 丨>丆[丁]{丆[丁]=丨;}}}}丑=丆;了.push(丑);}了}fn 傝(l:&J,了:&[[F;Q]],乜:G,上:C,k:C,乽:M,)->G{let 丵=l.map().valid;let mut 万=G::T;let
mut 丁=上;let mut k=k.min(了.len()-1);while k>0&&了[k][丁]>0{let Some(丆)=(G::丁(丁).丏()&丵).iter().filter(|&n|了[k-1][n]>F::MIN).max_by_key(|&n|{(F::from(乜.test(n))+了[k-1][n],std::cmp::Reverse(亟(乽,n)),)})else{break;};if
乜.test(丆){万.set(丆);}丁=丆;k-=1;}万}fn 丕(l:&J,乍:&Settings1)->K<L>{let 七=l.両();let 乓=伂::of(l);let mut 专=l.clone();let mut 万=K::new();let 业=为(l,l.丒(1-七));let
乽=乍.举.乻(七);let 丈:K<C> =僆(乽,l.亍());let 偹=(l.下(七)/俉).max(0)as C;let 仇=match 乍.亄{仪::亖=>冾(l,&乍.举).min(偹),仪::倒=>偹,};let mut 低:K<仾> =丈.iter().map(|&c|仾::佌(c)).collect();低.extend(std::iter::repeat_n(仾::俈,仇));let
亥=処(l,&乓,乍,低.len()+乍.俣);let 凱=亓(l);let 丶=乓.休();let n=低.len().max(亥.len());let mut 不=vec![vec![0i64;n];n];for(亞,&与)in 亥.iter().enumerate(){for(佒,仺)in 不[亞].iter_mut().enumerate(){let
Some(&兗)=低.get(佒)else{*仺=俊;continue;};let 侈=match 兗{仾::佌(丁)=>{let d=l.map().丛(丁,与);if d==I::MAX{None}else{Some(F::from(d)-1)}}仾::俈=>凱.iter().map(|c|l.map().丛(c,与)).filter(|&d|d!=I::MAX).min().map(F::from),};*仺=match
侈{None=>俊,Some(侈)=>{let 丱=F::from(业[与])-1;let 仱=乍.仱*(侈-丱).max(0);let 俒=if 丶.test(与){乍.俚}else{0};(侈+仱-俒).max(0)}};}}let 党=冗(&不);let mut 俨:K<(C,C)> =K::new();let
mut 倊:K<(F,C)> =K::new();for(亞,&与)in 亥.iter().enumerate(){let 佒=党[亞];if 不[亞][佒]>=俊{continue;}match 低.get(佒){Some(仾::佌(丁))=>俨.push((*丁,与)),Some(仾::俈)=>倊.push((不[亞][佒],与)),None=>{}}}let
mut 丮=l.map().valid.世(l.丒(0)|l.丒(1));let mut 傐:K<C> =K::new();let mut 侥=G::T;let 仄=|丁:C|{let 丅=l.佲(丁).unwrap_or(1);let 佫=丮|l.丒(1-七);(G::丁(丁).丏()&佫&l.之(七,丅)).count()};俨.sort_by_key(|&(丁,与)|{let
冇=if 乍.俤{仄(丁)}else{0};(冇,l.map().丛(丁,与),亟(乽,丁),)});for&(上,与)in&俨{let Some(丅)=专.佲(上)else{continue;};let 丳=专.之(七,丅);let d=专.map().丛(上,与);let 乜=(丮|专.丒(1-七)).世(侥);let
佞=d.saturating_add(乍.侏);let 了=偷(&专,乜,与,佞.saturating_sub(1));let 伣=了[了.len()-1];let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|伣[c]>F::MIN).max_by_key(|&c|{let
八=d.saturating_sub(专.map().丛(c,与));let 佫=丮.test(c)||专.丒(1-七).test(c);(佫&&乍.倇,F::from(乜.test(c))+伣[c],八,丬(c,丮),std::cmp::Reverse(亟(乽,c)),)}).filter(|&c|{丮.test(c)||专.丒(1-七).test(c)||专.map().丛(c,与)<d});if
let Some(两)=丆{if 倅(&mut 专,上,两,&mut 万){丮.clear(两);傐.push(上);if 乍.reserve{侥|=傝(&专,&了,乜,两,了.len()-1,乽);}}}}let 严=为(l,l.丒(七));let mut 么=G::T;for c in 丮.iter(){if
严[c]<=业[c]{么.set(c);}}for&上 in&丈{if 傐.contains(&上)||!专.亍().test(上){continue;}let Some(丅)=专.佲(上)else{continue;};let 丳=专.之(七,丅);let 佫=(G::丁(上).丏()&丮&丳).iter().max_by_key(|&c|{(丬(c,丮),业[c]==I::MAX,std::cmp::Reverse(亟(乽,c)),)});if
let Some(两)=佫{if 倅(&mut 专,上,两,&mut 万){丮.clear(两);}continue;}let 丟=[么&丮,丮].into_iter().find_map(|且|{且.iter().min_by_key(|&c|(专.map().丛(上,c),亟(乽,c)))});if
let Some(丟)=丟{let d=专.map().丛(上,丟);let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|专.map().丛(c,丟)<d).min_by_key(|&c|亟(乽,c));if let Some(两)=丆{倅(&mut 专,上,两,&mut
万);}}}倊.sort_by_key(|&(不,与)|(不,亟(乽,与)));let mut 俱=0usize;for&(_,与)in&倊{if 专.下(七)<俉{break;}let 且=亓(&专);let Some(丼)=且.iter().map(|c|专.map().丛(c,与)).min()else{break;};let
乜=(丮|专.丒(1-七)).世(侥);let 了=偷(&专,乜,与,丼.saturating_add(乍.侏));let 伣=了[了.len()-1];let 丁=且.iter().filter(|&c|专.map().丛(c,与)==丼).max_by_key(|&c|{(伣[c],丬(c,丮),std::cmp::Reverse(亟(乽,c)),)});let
Some(丁)=丁 else{break;};let(x,y)=倏(丁);if 俷(&mut 专,L::乐{丅:1,x,y},&mut 万){丮.clear(丁);俱+=1;if 乍.reserve{侥|=傝(&专,&了,乜,丁,了.len()-1,乽);}}}if 乍.fill&&乍.亄==仪::亖{while
俱<仇&&专.下(七)>=俉{let 丁=(亓(&专)&丮).iter().max_by_key(|&c|{(丬(c,丮),std::cmp::Reverse(业[c]),std::cmp::Reverse(亟(乽,c)),)});let Some(丁)=丁 else{break;};let(x,y)=倏(丁);if!俷(&mut
专,L::乐{丅:1,x,y},&mut 万){break;}丮.clear(丁);俱+=1;}}万}const 僷:F=15;const 儑:F=6;const 偆:F=10;const 儧:I=3;const 儶:M=false;const 僼:F=0;const fn 侘(丂:C)->C{if
丂==0{1}else{Q-2}}const fn 亟(乻:M,丁:C)->C{if 乻{Q-1-丁}else{丁}}fn 僆(乻:M,且:G)->K<C>{let mut 万:K<C> =且.iter().collect();if 乻{万.reverse();}万}#[derive(Clone,Copy)]struct
Z{open:F,侌:F,健:I,俫:F,佛:F,傌:F,佨:I,偤:F,偣:F,位:F,伫:F,伻:F,乭:F,伯:F,份:F,伄:F,侪:M,供:M,侘:F,}impl Z{const fn 乻(&self,丂:C)->M{if 丂==1{self.侪}else{self.供}}const 仭:Z=Z{open:3,侌:2,健:12,俫:4,佛:僷,傌:儑,佨:儧,偤:2,偣:2,位:0,伫:0,伻:0,乭:0,伯:0,份:0,伄:0,侪:儶,供:false,侘:僼,};const
fn 刀(self,伫:F,伻:F,乭:F)->Z{Z{伫,伻,乭,..self}}const fn 凿(self,伯:F,份:F)->Z{Z{伯,份,..self}}}fn 佴(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 为(l:&J,上:G)->[I;Q]{let mut
乔=[I::MAX;Q];let 丵=l.map().valid;let mut 乘=上&丵;let mut 乒=乘;let mut d=0u8;while!乘.is_empty(){for 丁 in 乘.iter(){乔[丁]=d;}let 丆=(乘.丏()&丵).世(乒);乒|=丆;乘=丆;d=d.saturating_add(1);}乔}fn
再(l:&J)->I{let 乔=为(l,l.丒(0));l.丒(1).iter().map(|丁|乔[丁]).min().unwrap_or(I::MAX)}struct 们<'a>{举:&'a Z,七:C,theirs:[I;Q],似:[I;Q],free:G,么:G,ours:G,义:G,丈:G,}impl
们<'_>{fn new<'a>(l:&J,举:&'a Z)->们<'a>{let 七=l.両();let 主=为(l,l.丒(七));let 业=为(l,l.丒(1-七));let 似=为(l,G::丁(U[1-七]));let 丮=l.map().valid.世(l.丒(0)|l.丒(1));let
mut 么=G::T;for 丁 in 丮.iter(){if 主[丁]<=业[丁]{么.set(丁);}}们{举,七,theirs:业,似,free:丮,么,ours:l.丒(七),义:l.map().义,丈:l.丈(七),}}fn value(&self,丁:C)->F{let 一=self;let
p=一.举;let 丬=F::from((G::丁(丁).丏()&一.free).count());let 亮=p.健;let 侌=F::from(亮)-F::from(一.theirs[丁].min(亮));let 仰=if p.俫>0{F::from(一.似[丁].min(30))/p.俫}else{0};let
丘=F::from((G::丁(丁).丏()&一.ours).count());let line=if 丘<=1{p.伻}else{0};let 乭=if 一.义.test(丁){p.乭}else{0};let 乭=if 丁==侘(一.七)&&一.义.test(丁){乭+p.侘}else{乭};let
侩=if 丬==0{p.伯}else{0};let 份=p.份*(22-F::from(一.似[丁].min(22)));let 伄=p.伄*F::from((G::丁(丁).丏()&一.丈).count());p.open*丬+p.侌*侌-仰+p.伫*丘-line+乭-侩+份-伄}fn 丑(&self,且:G)->P<C>{let
乽=self.举.乻(self.七);且.iter().max_by_key(|&丁|(self.value(丁),std::cmp::Reverse(亟(乽,丁))))}fn 俜(&mut self,丁:C){let 一=self;一.free.clear(丁);一.么.clear(丁);一.ours.set(丁);一.丈.set(丁);}}fn
佥(l:&mut J,丗:L,万:&mut Vec<L>)->M{let 介=l.乖(丗);if 介{万.push(丗);}介}fn 傸(l:&mut J,上:C,两:C,万:&mut Vec<L>)->M{let Some((丌,_))=l.仗(上)else{return false;};let(x,y)=佴(两);佥(l,L::五{丌,x,y},万)}fn
凵(h:F,k:F)->F{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-偆}fn 凎(l:&J,举:&Z)->K<L>{佱(l,举,乨::亖)}#[derive(Clone,Copy,PartialEq)]enum 乨{亖,仙{乌:I,丈:I},}fn 佱(l:&J,举:&Z,亄:乨)->K<L>{let
mut 专=l.clone();let mut 丕=们::new(l,举);let mut 万=K::new();仁(&mut 专,&mut 丕,&mut 万);match 亄{乨::亖=>凅(&mut 专,&mut 丕,&mut 万),乨::仙{乌,丈}=>{冄(&mut 专,&mut 丕,乌,丈,&mut
万)}}万}fn 仁(l:&mut J,丕:&mut 们<'_>,万:&mut Vec<L>){let 七=丕.七;let mut 仟:K<C> =K::new();loop{let 丳=l.之(七,1);let mut 伓:P<(O,C)> =None;for 上 in 僆(丕.举.乻(七),l.亍()){if
仟.contains(&上){continue;}let 仄=(G::丁(上).丏()&丕.free&丳).count();if 仄==0{仟.push(上);}else if 伓.is_none_or(|(n,_)|仄<n){伓=Some((仄,上));}}let Some((_,上))=伓 else{break;};丕.丈.clear(上);match
丕.丑(G::丁(上).丏()&丕.free&丳){Some(两)if 傸(l,上,两,万)=>丕.俜(两),_=>{丕.丈.set(上);仟.push(上);}}}for 上 in 仟{if!l.亍().test(上){continue;}let 与=[丕.么,丕.free].into_iter().find_map(|且|{且.iter().min_by_key(|&丁|{(l.map().丛(上,丁),亟(丕.举.乻(七),丁),)})});if
let Some(与)=与{傸(l,上,与,万);}}}fn 凅(l:&mut J,丕:&mut 们<'_>,万:&mut Vec<L>){let 七=丕.七;let p=丕.举;let h=(p.佛-F::from(l.乙())).max(p.傌);let 凭=(F::from(再(l))-p.偤).max(0)/p.偣.max(1)+p.位;loop{let
下=l.下(七);let 丈=l.倍(七)as F;let 众=F::from(丕.么.count());let 丁=丕.丑(l.仴(七)&丕.free&l.之(七,1));let 僋=凵(h,(众/(丈+1)).min(凭));let 偛=丁.is_some()&&下>=偆&&僋>0;let 傍=4*h-人;let
乭=傎(l,丕);let 兦=乭.is_some()&&下>=人&&傍>0;if 兦&&(!偛||傍>=僋){let(x,y)=佴(乭.unwrap_or_default());if 佥(l,L::付{x,y},万){continue;}break;}let Some(丁)=丁.filter(|_|偛)else{break;};let(x,y)=佴(丁);if!佥(l,L::乐{丅:1,x,y},万){break;}丕.俜(丁);}}fn
傎(l:&J,丕:&们<'_>)->P<C>{let 七=丕.七;(l.map().义&l.丄(七)&l.伇()).iter().filter(|&乭|丕.theirs[乭]>丕.举.佨).min_by_key(|&乭|{(l.map().丛(U[七],乭),亟(丕.举.乻(七),乭),)})}fn
冄(l:&mut J,丕:&mut 们<'_>,乌:I,丈:I,万:&mut Vec<L>,){let 七=丕.七;for _ in 0..乌{let Some(乭)=傎(l,丕)else{break;};let(x,y)=佴(乭);if!佥(l,L::付{x,y},万){break;}}for _
in 0..丈{let Some(丁)=丕.丑(l.仴(七)&丕.free&l.之(七,1))else{break;};let(x,y)=佴(丁);if!佥(l,L::乐{丅:1,x,y},万){break;}丕.俜(丁);}}fn 乑(l:&J)->M{if l.丣().is_some(){return
false;}let 七=l.両();let 下=l.下(七);let 串=伜::new(l,七,true);l.丒(1-七).iter().any(|丁|串.不[丁]<=下)}#[derive(Clone,Copy)]struct 乏{乧:I,亄:乨,}const 倐:I=I::MAX;const
僝:[乨;8]=[乨::亖,乨::仙{乌:0,丈:0},乨::仙{乌:0,丈:1},乨::仙{乌:0,丈:2},乨::仙{乌:0,丈:倐,},乨::仙{乌:1,丈:0},乨::仙{乌:1,丈:1},乨::仙{乌:1,丈:倐,},];struct 侷<'a>{丸:&'a[Z],仳:Z,rest:乏,仞:P<乯>,乍:Settings2,}impl
侷<'_>{fn 举(&self,丞:乏)->&Z{&self.丸[C::from(丞.乧)%self.丸.len()]}fn 三(&self,l:&J,丞:乏)->K<L>{佱(l,self.举(丞),丞.亄)}}fn 兕(l:&J,三:&[L],仳:&Z)->(J,M){let mut 丆=l.clone();丆.佦(三);if
丆.丣().is_some()||乑(&丆){return(丆,true);}let 乥=凎(&丆,仳);丆.佦(&乥);let 代=丆.丣().is_some()||乑(&丆)||丆.乙()>倚;(丆,代)}fn 凄(l:&J,丙:&[乏],伅:&侷<'_>)->K<个>{let 七=l.両();let
mut 佝=vec![佩(l,七)];let mut 云=l.clone();for 丕 in 0..倚 as C{let 丞=丙.get(丕).copied().unwrap_or(伅.rest);let 三=伅.三(&云,丞);let(丆,代)=兕(&云,&三,&伅.仳);if 代{break;}云=丆;佝.push(佩(&云,七));}佝}fn
佩(l:&J,七:C)->个{let mut hash:个=0xcbf29ce484222325;let mut 俲=|佀:个|hash=(hash^佀).wrapping_mul(0x0100000001b3);for(凥,乗)in[l.丒(七),l.丈(七),l.乌()].into_iter().enumerate(){for
丁 in 乗.iter(){俲(((凥 as 个)<<8)|丁 as 个);}俲(0xff);}俲(l.下(七)as 个);hash}enum 亭{伟{临:C,亊:C,乃:仨,侤:O,},佷(Settings1),}enum 企{倷,候,}struct 事{亷:亭,丸:K<Z>,仳:Z,丙:K<乏>,侑:K<个>,伔:C,中:O,佮:企,代:M,}impl
事{fn new(亷:亭,丸:K<Z>,仳:Z)->事{事{亷,丸,仳,丙:K::new(),侑:K::new(),伔:0,中:0,佮:企::倷,代:false,}}fn 刁(mut self,佮:企)->事{self.佮=佮;self}fn 凁(&mut self,l:&J)->M{let 一=self;let
凙=matches!(一.亷,亭::伟{..}|亭::佷(_));let 凃=!凙&&一.中>0&&一.伔>=一.侑.len();if!一.代&&(凃||乑(l)){一.代=true;}!一.代}fn end(&mut self){self.代=true;}fn 丕(&mut self,l:&J,仞:P<乯>)->K<L>{let
一=self;if 一.中==0&&matches!(一.亷,亭::伟{..}){let 七=l.両();let 兙=match 一.佮{企::倷=>false,企::候=>七==1,};if 兙{let 乻=冫(l,七);for 举 in 一.丸.iter_mut(){if 七==1{举.侪=乻;}else{举.供=乻;}}}}let
伅=侷{丸:&一.丸,仳:一.仳,rest:乏{乧:0,亄:乨::亖,},仞,乍:Settings2::DEFAULT,};if let 亭::佷(乍)=一.亷{一.中+=1;一.伔+=1;return 丕(l,&乍);}let 七=l.両();let 况=一.侑.get(一.伔)==Some(&佩(l,七));let
冃=matches!(一.亷,亭::伟{侤,..}if 侤>0&&l.乙()>=侤);if!况||冃{let 亜=一.中==0;一.丙=match 一.亷{亭::伟{临,亊,乃,..}=>{let 乃=&乃;let 乲=儠;let mut 乊=丙(l,&一.丸,乲,临,亊,仞,乃,);乊.resize(临,乲);乊}亭::佷(_)=>K::new(),};一.侑=match
一.亷{亭::伟{..}=>凚(l,&一.丸,&一.丙),_=>凄(l,&一.丙,&伅),};一.伔=0;一.中+=1;}let 丞=一.丙.get(一.伔).copied().unwrap_or(伅.rest);一.伔+=1;伅.三(l,丞)}}fn 凚(l:&J,丸:&[Z],丙:&[乏])->K<个>{let
七=l.両();let mut 佝=K::with_capacity(丙.len());let mut 云=l.clone();for&丞 in 丙{if 云.丣().is_some(){break;}佝.push(佩(&云,七));云=俌(&云,&三(&云,丸,丞));}佝}const 倚:O=20;const
充:F=3;#[derive(Clone,Copy)]struct Settings2{临:F,}impl Settings2{const DEFAULT:Settings2=Settings2{临:充};}fn 乊(l:&J,上:G)->[I;Q]{let 丵=l.map().valid;let mut
乔=[I::MAX;Q];let mut 乘=上&丵;let mut 乒=乘;let mut d=0u8;while!乘.is_empty(){for 丁 in 乘.iter(){乔[丁]=d;}let 丆=(乘.丏()&丵).世(乒);乒|=丆;乘=丆;d=d.saturating_add(1);}乔}fn
凹(l:&J,丂:C)->F{let 严=乊(l,l.丄(丂));let 业=乊(l,l.丄(1-丂));l.map().valid.iter().map(|丁|match 严[丁].cmp(&业[丁]){_ if 严[丁]==I::MAX=>0,std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}const
儩:[Z;27]=丸();const 儠:乏=乏{乧:16,亄:乨::亖,};const fn 丸()->[Z;27]{let 伫=[0,2,4];let 伻=[0,3,6];let 份=[0,1,2];let mut 万=[Z::仭;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let
伯=if g>0||t>0{4}else{0};万[i]=Z::仭.刀(伫[g],伻[t],0).凿(伯,份[w]);i+=1;}万}#[derive(Default)]struct 俅{且:F,丢:F,下:F,买:F,丷:F,佯:F,串:F,伙:F,}#[derive(Clone,Copy)]struct
仨{且:F,丢:F,下:F,丷:F,买:F,佯:F,串:F,伙:F,丶:F,伥:M,丽:亣,}#[derive(Clone,Copy,PartialEq)]enum 亣{倮,倜(侸),侺{亮:F},仿(仿),倘,}fn 凮(l:&J,丂:C)->[I;Q]{let 严=为(l,G::丁(U[丂]));let
业=为(l,G::丁(U[1-丂]));let mut 从=G::T;let mut 么=G::T;for c in l.map().valid.iter(){if 严[c]==I::MAX||业[c]==I::MAX{continue;}if 严[c]==业[c]{从.set(c);}if 严[c]<=业[c]{么.set(c);}}let
d=为(l,从);let mut 万=[I::MAX;Q];for c in 么.iter(){万[c]=d[c];}万}fn 兟(l:&J,丂:C,从:&[I;Q])->F{let d=为(l,l.丄(丂));(0..Q).filter(|&c|从[c]!=I::MAX&&d[c]!=I::MAX).map(|c|match
d[c].cmp(&从[c]){std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仿{儚,}impl
仿{fn 伾(self,a:F,b:F,d:F)->F{let 仆=(a-b).abs()/2;match self{仿::儚=>a.min(d/2),}}}fn 冈(l:&J,丂:C,俥:仿)->[F;Q]{let 严=为(l,G::丁(U[丂]));let 业=为(l,G::丁(U[1-丂]));let
d=F::from(严[U[1-丂]]);let mut 万=[0;Q];for c in 0..Q{if 严[c]!=I::MAX&&业[c]!=I::MAX{万[c]=俥.伾(F::from(严[c]),F::from(业[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侸{儷(F),}impl 侸{fn 伾(self,仆:F)->F{match self{侸::儷(亩)=>(亩-仆).max(0).pow(2),}}}type 佾=[F;4];fn 凔(l:&J,丂:C)->[F;Q]{struct 佃{丄:G,亘:[佶;Q],乴:[佶;Q],size:[F;Q],丷:[F;Q],仼:佶,}fn
优(d:&mut 佃,v:C){d.仼+=1;d.亘[v]=d.仼;d.乴[v]=d.仼;d.size[v]=1;for w in(G::丁(v).丏()&d.丄).iter(){if d.亘[w]==0{优(d,w);d.size[v]+=d.size[w];d.乴[v]=d.乴[v].min(d.乴[w]);if
d.乴[w]>=d.亘[v]{d.丷[v]+=d.size[w];}}else{d.乴[v]=d.乴[v].min(d.亘[w]);}}}let mut d=佃{丄:l.丄(丂),亘:[0;Q],乴:[0;Q],size:[0;Q],丷:[0;Q],仼:0,};let 乵=U[丂];if d.丄.test(乵){优(&mut
d,乵);}d.丷[乵]=0;d.丷}fn 凖(l:&J,丂:C)->俅{let 丄=l.丄(丂);let 丷=凔(l,丂);let 似=为(l,G::丁(U[1-丂]));let mut 万=俅{且:F::from(丄.count()),丢:l.丢(丂),下:l.下(丂),串:F::MAX,伙:凹(l,丂)/2,..俅::default()};for
丁 in 丄.iter(){if 丷[丁]>0{万.买+=1;万.丷=万.丷.max(丷[丁]);}if 丁!=U[丂]&&(G::丁(丁).丏()&丄).count()<=1{万.佯+=1;}万.串=万.串.min(F::from(似[丁]));}万}fn 凸(l:&J,丂:C,乃:&仨,你:G)->F{let
伍=F::from((l.丒(丂)&你).count());let s=凖(l,丂);let o=乃;o.且*s.且+o.丢*s.丢+o.下*s.下-o.丷*s.丷-o.买*s.买-o.佯*s.佯-o.串*s.串.min(30)+o.伙*s.伙+o.丶*伍}fn 休(l:&J)->G{伂::of(l).休()}fn
冨(l:&J)->G{let 严=为(l,G::丁(U[0]));let 业=为(l,G::丁(U[1]));let mut 丿=G::T;for c in l.map().valid.iter(){if 严[c]!=I::MAX&&业[c]!=I::MAX&&严[c].abs_diff(业[c])<=2{丿.set(c);}}丿}fn
伖(l:&J)->[F;Q]{let a=为(l,G::丁(U[0]));let b=为(l,G::丁(U[1]));let mut 万=[F::MAX;Q];for c in 0..Q{if a[c]!=I::MAX&&b[c]!=I::MAX{万[c]=F::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伢{丶:G,丿:G,乧:[F;Q],伖:[F;Q],乘:G,front:[I;Q],}impl 伢{fn of(l:&J,乃:&仨)->伢{let 傈=matches!(乃.丽,亣::倮);let mut 乧=[0;Q];if let 亣::倜(兲)=乃.丽{for(w,仆)in 乧.iter_mut().zip(伖(l)){*w=if
仆==F::MAX{0}else{兲.伾(仆)};}}if let 亣::仿(俥)=乃.丽{乧=冈(l,l.両(),俥);}let(凌,乘)=match 乃.丽{亣::侺{..}=>{let r=伖(l);let mut f=G::T;for(c,&仆)in r.iter().enumerate(){if
仆==0{f.set(c);}}(r,f)}_=>([F::MAX;Q],G::T),};伢{乧,伖:凌,乘,front:if 乃.丽==亣::倘{凮(l,l.両())}else{[I::MAX;Q]},丶:if 乃.丶!=0||傈{伂::of(l).休()}else{G::T},丿:if 傈{冨(l)}else{G::T},}}}fn
估(l:&J,丂:C,乃:&仨,乓:伢)->佾{let 伺=凸(l,丂,乃,乓.丶);match 乃.丽{亣::倜(_)|亣::仿(_)=>{let 丄=l.丄(丂);let 凼:F=丄.iter().map(|c|乓.乧[c]).sum();[F::from(丄.count()),凼,伺,0]}亣::侺{亮}=>{let
丄=l.丄(丂);let d=为(l,丄);let 伉:F=乓.乘.iter().map(|c|F::from(d[c]).min(亮)).sum();[F::from(丄.count()),-伉,伺,0]}亣::倘=>[F::from(l.丄(丂).count()),兟(l,丂,&乓.front),伺,0,],亣::倮=>{let
丒=l.丒(丂);let 丶=F::from((丒&乓.丶).count());let 丿=F::from((丒&乓.丿).count());match 乃.丽{_=>[F::from(l.丄(丂).count()),丶,丿,伺],}}}}fn 俌(l:&J,三:&[L])->J{let mut 丆=l.clone();丆.佦(三);if
丆.丣().is_none(){丆.佦(&[]);}丆}const 們:I=I::MAX;fn 三(l:&J,丸:&[Z],丞:乏)->K<L>{if 丞.乧==們{let 乍=Settings1{举:丸.first().copied().unwrap_or(Z::仭),亄:if 丞.亄==乨::亖{仪::亖}else{仪::倒},..Settings1::DEFAULT};return
丕(l,&乍);}佱(l,&丸[C::from(丞.乧)%丸.len()],丞.亄,)}fn 傡(l:&J,丸:&[Z],丙:&[乏],乲:乏,临:C,)->J{let mut 云=l.clone();for 丕 in 0..临{if 云.丣().is_some(){break;}let 丞=丙.get(丕).copied().unwrap_or(乲);云=俌(&云,&三(&云,丸,丞));}云}fn
凟(l:&J,丸:&[Z],伥:M)->K<(乏,K<L>)>{let mut 万:K<(乏,K<L>)> =K::new();if 伥{for 亄 in[乨::亖,乨::仙{乌:0,丈:I::MAX,},]{let 丞=乏{乧:們,亄,};let c=三(l,丸,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}for
乧 in 0..丸.len().min(C::from(I::MAX)){for&亄 in&僝{let 丞=乏{乧:乧 as I,亄,};let c=三(l,丸,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}万}fn 兝(l:&J,丸:&[Z],乲:乏,临:C,亊:C,仞:P<乯>,乃:&仨,)->K<乏>{let
七=l.両();let 佤=||仞.is_some_and(|t|乯::now()>=t);let 乓=伢::of(l,乃);let 仔=|丙:&[乏]|估(&傡(l,丸,丙,乲,临),七,乃,乓);let mut 丑:(佾,K<乏>)=(仔(&[]),K::new());let mut 乘:K<(J,K<乏>)>
=vec![(l.clone(),K::new())];for 亰 in 0..临{let mut 仝:K<(佾,J,K<乏>)> =K::new();let mut 乒:HashMap<个,C> =HashMap::new();for(傑,丙)in&乘{if 佤(){break;}for(丞,c)in
凟(傑,丸,乃.伥){let 丆=俌(傑,&c);let mut 俙=丙.clone();俙.push(丞);let v=估(&丆,七,乃,乓);let 估=佩(&丆,七);match 乒.get(&估){Some(&丫)if 仝[丫].0>=v=>{}Some(&丫)=>仝[丫]=(v,丆,俙),None=>{乒.insert(估,仝.len());仝.push((v,丆,俙));}}}}if
仝.is_empty(){break;}仝.sort_by(|a,b|b.0 .cmp(&a.0));仝.truncate(亊);let 二=亰+1==临||佤();for(i,(_,_,丙))in 仝.iter().take(if 二{亊}else{1}).enumerate(){if i>0&&佤(){break;}let
v=仔(丙);if v>丑.0{丑=(v,丙.clone());}}if 二{break;}乘=仝.into_iter().map(|(_,s,p)|(s,p)).collect();}丑.1}fn 丙(l:&J,丸:&[Z],乲:乏,临:C,冧:C,仞:P<乯>,乃:&仨,)->K<乏>{let 七=l.両();let
乓=伢::of(l,乃);let 仔=|丙:&[乏]|估(&傡(l,丸,丙,乲,临),七,乃,乓);let mut 丑:(佾,K<乏>)=(仔(&[]),K::new());let mut 亊=2;loop{let 乢=兝(l,丸,乲,临,亊,仞,乃);let v=仔(&乢);if v>丑.0{丑=(v,乢);}let
佤=仞.is_some_and(|t|乯::now()>=t);if 佤||(仞.is_none()&&亊>=冧){break;}亊*=2;}丑.1}const 儯:O=7;fn 傚(丂:C,乻:M)->Z{Z{佨:I::MAX,伄:2,佛:18,位:0,侪:乻&&丂==1,供:乻&&丂==0,..Z::仭}}fn
傪(l:&J,七:C,乻:M)->F{let mut l=l.clone();let 主=傚(七,乻);let 业=傚(1-七,false);loop{if l.丣().is_some()||l.乙()>=儯||乑(&l){break;}let 举=if l.両()==七{&主}else{&业};let
三=佱(&l,举,乨::亖);l.佦(&三);}let 严=为(&l,l.丄(七));let 丧=为(&l,l.丄(1-七));let mut 仂=0;for c in l.map().valid.iter(){match 严[c].cmp(&丧[c]){std::cmp::Ordering::Less=>仂+=1,std::cmp::Ordering::Greater=>仂-=1,std::cmp::Ordering::Equal=>{}}}仂}fn
冫(l:&J,七:C)->M{傪(l,七,true)>=傪(l,七,false)}const 僶:C=4+12;fn 临(俬:impl BufRead,mut 侟:impl Write,mut 俎:impl FnMut(&str,&str,O,乯)->九,)->Result<(),九>{let mut
乚=倯{傦:俬};let Some(亜)=乚.line()?else{return Ok(());};let mut 伮=format!("{}\n",亜);乚.take(丝(&亜,"mine spot count")?,&mut 伮)?;let mut 丕=0;loop{let Some(亜)=乚.line()?else{return
Ok(());};let 乎=乯::now();丕+=1;let mut 亹=format!("{}\n",亜);乚.take(僶-1,&mut 亹)?;for 乸 in["building count","unit count"]{let line=乚.储()?;let n=丝(&line,乸)?;亹.push_str(&line);亹.push('\n');乚.take(n,&mut
亹)?;}let 俎=俎(&伮,&亹,丕,乎);writeln!(侟,"{}",俎).and_then(|()|侟.flush()).map_err(|伈|format!("turn {}: cannot write the answer: {}",丕,伈))?;}}struct 倯<R>{傦:R,}impl<R:BufRead>倯<R>{fn
line(&mut self)->Result<P<九>,九>{let mut line=九::new();match self.傦.read_line(&mut line){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(line.trim_end_matches(['\r','\n']).to_string())),Err(伈)=>Err(format!("cannot read input: {}",伈)),}}fn
储(&mut self)->Result<九,九>{self.line()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:C,亹:&mut String)->Result<(),九>{for
_ in 0..n{亹.push_str(&self.储()?);亹.push('\n');}Ok(())}}fn 丝(line:&str,乸:&str)->Result<C,九>{match line.trim().parse::<C>(){Ok(n)if n<=儇=>Ok(n),_=>Err(format!("bad {} {line:?}",乸)),}}const
儇:C=144;const 儿:F=3;const 僾:F=2;const 儋:C=16;fn 冿(l:&J,万:&mut Vec<L>){let 丂=l.両();let mut 亷=倸{s:l.clone(),丂,丱:1-丂,与:U[1-丂],侗:U[丂],丕:l.乙(),万,};亷.run();}struct
倸<'a>{s:J,丂:C,丱:C,与:C,侗:C,丕:O,万:&'a mut Vec<L>,}fn 侰(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俳(丌:O,丁:C)->L{let(x,y)=侰(丁);L::五{丌,x,y}}fn 僇(丅:I,丁:C)->L{let(x,y)=侰(丁);L::乐{丅,x,y}}impl
倸<'_>{fn run(&mut self){let 一=self;if 一.佟(){return;}一.仁();if 一.佟(){return;}一.交();一.仇();}fn 乔(&self,上:C,两:C)->F{F::from(self.s.map().丛(上,两))}fn 乖(&mut self,丗:L)->M{let
亅=self.s.乖(丗);if 亅{self.万.push(丗);}亅}fn 伿(&self,乄:&J)->M{乄.丣()==Some(井::亽(self.丂))}fn 佟(&mut self)->M{let 一=self;if 一.s.丣().is_some(){return false;}for
丁 in 一.s.亍().iter(){if 一.乔(丁,一.与)!=1{continue;}let Some((丌,_))=一.s.仗(丁)else{continue;};let 丗=俳(丌,一.与);let mut 乄=一.s.clone();if 乄.乖(丗)&&一.伿(&乄){return 一.乖(丗);}}let
Some(並)=一.全()else{return false;};let mut 乄=一.s.clone();if!並.iter().all(|&丗|乄.乖(丗))||!一.伿(&乄){return false;}for 丗 in 並{一.乖(丗);}true}fn 全(&self)->P<K<L>>{let
一=self;const 倢:F=F::MAX;let 亵=一.s.乆().什();let 丳:K<G> =(1..=亵).map(|丅|一.s.之(一.丂,丅)).collect();let 余=|丁:C|{丳.iter().position(|乗|乗.test(丁)).map(|丐|(丐 as I+1,10*(丐
as F+1)))};let 丄=一.s.丄(一.丂);let mut 不=[倢;Q];let mut 习=[C::MAX;Q];let mut 亅=[false;Q];for 丁 in 丄.iter(){不[丁]=0;}loop{let mut 丆:P<C> =None;for 丁 in 0..Q{if!亅[丁]&&不[丁]<倢&&丆.is_none_or(|n|不[丁]<不[n]){丆=Some(丁);}}let
Some(丁)=丆 else{break;};if 不[丁]>一.s.下(一.丂){break;}亅[丁]=true;if 丁==一.与{break;}for&乹 in&一.s.map().丏[0][丁]{if 乹==亼{break;}let 乹=C::from(乹);if 亅[乹]||丄.test(乹){continue;}let
Some((_,价))=余(乹)else{continue;};if 不[丁]+价<不[乹]{不[乹]=不[丁]+价;习[乹]=丁;}}}if 不[一.与]>一.s.下(一.丂){return None;}let mut 並=K::new();let mut 丁=一.与;while!丄.test(丁){let(丅,_)=余(丁)?;並.push(僇(丅,丁));丁=习[丁];}並.reverse();Some(並)}fn
乜(&self,乛:&J)->F{let(七,任)=(self.丂,self.丱);let 习=&self.s;let 丝=|乗:G|F::from(乗.count());let 丘=丝(乛.丒(七))-丝(习.丒(七));let 他=丝(习.丒(任))-丝(乛.丒(任));let 俰=丝(习.丄(任))-丝(乛.丄(任));let
侙=习.伳(任)-乛.伳(任);let 乌=丝(习.乌()&习.丒(任))-丝(乛.乌()&乛.丒(任));12*丘+20*他+8*(俰-他).max(0)+5*侙+25*乌}fn 傴(&self,丁:C)->F{let 一=self;let 乭=一.s.map().义.test(丁);if 乭&&一.s.乆().侇()&&!一.s.丒(一.丂).test(丁){20}else{0}}fn
偯(&self,丠:F)->M{let 一=self;一.s.丈(一.丱).iter().any(|丁|一.乔(丁,一.侗)<=丠)}fn 仁(&mut self){let 一=self;let mut 丈:K<(F,C)> =一.s.亍().iter().map(|丁|(一.乔(丁,一.与),丁)).collect();丈.sort_unstable();for(亳,丁)in
丈{if 一.s.丣().is_some(){return;}let Some((丌,丅))=一.s.仗(丁)else{continue;};let 丳=一.s.之(一.丂,丅);let 乹=一.s.map().丏[一.丂][丁];let mut 丑:P<(F,C)> =None;for&丆 in 乹.iter().take_while(|&&丆|丆!=亼){let
丆=C::from(丆);if!丳.test(丆){continue;}let mut 乄=一.s.clone();if!乄.乖(俳(丌,丆)){continue;}let 丨=if 一.伿(&乄){100000}else{一.乜(&乄)+10*(亳-一.乔(丆,一.与))+一.傴(丆)};if 丑.is_none_or(|(亩,_)|丨>亩){丑=Some((丨,丆));}}if
let Some((丨,丆))=丑{if 丨>0{一.乖(俳(丌,丆));}}}}fn 交(&mut self){let 一=self;if 一.s.丣().is_some(){return;}if 一.偯(儿){一.凰();}else{一.乌();}}fn 凰(&mut self){let 一=self;if!一.s.乆().伤()||一.s.下(一.丂)<人{return;}let
乹=一.s.map().丏[一.丂][一.侗];let 且:K<C> =乹.iter().take_while(|&&丁|丁!=亼).map(|&丁|C::from(丁)).collect();let 主=一.s.丒(一.丂);if 且.iter().any(|&丁|主.test(丁)&&一.s.书().test(丁)){return;}for
丁 in 且{let(x,y)=侰(丁);if 一.乖(L::亢{x,y}){return;}}}fn 乌(&mut self){let 一=self;if!一.s.乆().侇(){return;}while 一.s.下(一.丂)>=人{let 丮=一.s.map().义&一.s.丒(一.丂)&一.s.丄(一.丂)&一.s.伇();let
Some(丁)=丮.iter().min_by_key(|&丁|(一.乔(丁,一.侗),丁))else{return;};let(x,y)=侰(丁);if!一.乖(L::付{x,y}){return;}}}fn 仇(&mut self){let 一=self;let 傩=if 一.丕<=3{0}else{5};for
_ in 0..儋{if 一.s.丣().is_some(){return;}let 下=一.s.下(一.丂);if 下<10{return;}let 冘=一.偯(僾);let 丼=一.s.仴(一.丂);let mut 丑:P<(F,L)> =None;let mut 倂:P<(F,L)> =None;let
mut 偔=G::T;for 丅 in 1..=一.s.乆().什(){let 丳=一.s.之(一.丂,丅);let 仄=(丼&丳).世(偔);偔=丳;let 价=10*F::from(丅);if 价>下{continue;}for 丁 in 仄.iter(){let 丗=僇(丅,丁);let mut
乄=一.s.clone();if!乄.乖(丗){continue;}let 乱=乄.下(一.丂);let 丢=乄.丢(一.丂);let 侙=一.s.伳(一.丱)-乄.伳(一.丱);let 兖=if 侙>0&&冘{乱+丢>=0}else{丢>=0&&(乱>=傩||侙>0)};if!兖{continue;}let
乜=一.乜(&乄);let 丨=乜+一.傴(丁)-6*一.乔(丁,一.与)-10*(F::from(丅)-1);if 乜>0{if 丑.is_none_or(|(亩,_)|丨>亩){丑=Some((丨,丗));}}else if 丢>=3&&乱>=傩+10&&丅==1{if 倂.is_none_or(|(亩,_)|丨>亩){倂=Some((丨,丗));}}}}let
Some((_,丗))=丑.or(倂)else{return;};if!一.乖(丗){return;}}}}fn 冐(l:&J,万:&mut Vec<L>){万.clear();冿(l,万);}const 亂:F=F::MAX;const 儊:C=8;struct 伜{不:[F;Q],习:[I;Q],}fn
体(l:&J,丂:C,仁:M,与:C)->F{偦(l,丂,亶(l,丂,仁),与)}fn 偦(l:&J,丂:C,亶:G,与:C)->F{let mut 不=亂;侒(l,丂,亶,|丞,new|{if new.test(与){不=10*丞 as F;}不!=亂});不}fn 偧(l:&J,丂:C,亶:G,与:C,丠:F,)->F{let
mut 不=亂;侒(l,丂,亶,|丞,new|{if 10*丞 as F>丠{return true;}if new.test(与){不=10*丞 as F;}不!=亂});不}fn 凇(l:&J,丂:C,亶:G,乂:F,与:C,丠:F,)->(G,F){let mut 乑=G::T;let mut
不=亂;侒(l,丂,亶,|丞,new|{let 丫=10*丞 as F;if 丫>乂&&(丫>丠||不!=亂){return true;}if 丫<=乂{乑|=new;}if 丫<=丠&&不==亂&&new.test(与){不=丫;}不!=亂&&丫+10>乂});(乑.世(l.丄(丂)),不)}fn
兮(l:&J,丂:C,仁:M,与:C,丠:F,)->F{偧(l,丂,亶(l,丂,仁),与,丠)}fn 凈(l:&J,丂:C,亶:G,乂:F)->G{let mut 乑=G::T;侒(l,丂,亶,|丞,new|{if 10*丞 as F>乂{return true;}乑|=new;false});乑.世(l.丄(丂))}fn
亶(l:&J,丂:C,仁:M)->G{if 仁&&丂==l.両(){l.亍()}else{G::T}}fn 侒(l:&J,丂:C,亶:G,mut 优:impl FnMut(C,G)->M,){let 亵=l.乆().什();let mut 余=[G::T;3];let mut 之=[G::T;3];let
mut 乒=G::T;for 丅 in 1..=亵{let 乗=l.之(丂,丅);之[C::from(丅)-1]=乗;余[C::from(丅)-1]=乗.世(乒);乒|=乗;}let mut 丬=[l.丄(丂),G::T,G::T,G::T];let 冭=亶&l.丈(丂);for 丅 in 1..=亵{let
凫=冭&l.伽(丅);丬[0]|=凫.丏()&之[C::from(丅)-1];}let mut 亅=G::T;for 丞 in 0..{let new=丬[丞%4].世(亅);丬[丞%4]=G::T;if 优(丞,new){return;}亅|=new;let 丆=new.丏().世(亅);for(伣,且)in
余.iter().enumerate(){丬[(丞+伣+1)%4]|=丆&*且;}if 丬.iter().all(|乗|乗.世(亅).is_empty()){break;}}}impl 伜{fn new(l:&J,丂:C,仁:M)->伜{let 亵=C::from(l.乆().什());let mut
丳=[G::T;3];for(丐,乗)in 丳.iter_mut().enumerate().take(亵){*乗=l.之(丂,丐 as I+1);}let 丄=l.丄(丂);let 丏=&l.map().丏[0];let mut 不=[亂;Q];let mut 习=[亼;Q];let mut 丬=[0u8;Q];let
mut 丝=0;let mut 傯=G::T;for 丁 in 丄.iter(){不[丁]=0;丬[丝]=丁 as I;丝+=1;}if 仁&&丂==l.両(){for 上 in l.亍().iter(){let Some(丅)=l.佲(上)else{continue;};let 乊=G::丁(上).丏()&丳[C::from(丅)-1];for
丁 in 乊.iter(){if 不[丁]!=0{不[丁]=0;丬[丝]=丁 as I;丝+=1;}}}}while 丝>0{let mut 丑=0;for 丐 in 1..丝{let(a,b)=(C::from(丬[丐]),C::from(丬[丑]));if(不[a],a)<(不[b],b){丑=丐;}}let
丁=C::from(丬[丑]);丝-=1;丬[丑]=丬[丝];傯.set(丁);for&丆 in&丏[丁]{if 丆==亼{break;}let 丆=C::from(丆);if 傯.test(丆)||丄.test(丆){continue;}let Some(丅)=丳[..亵].iter().position(|乗|乗.test(丆))else{continue;};let
僅=不[丁]+10*(丅 as F+1);if 僅<不[丆]{if 不[丆]==亂{丬[丝]=丆 as I;丝+=1;}不[丆]=僅;习[丆]=丁 as I;}}}伜{不,习}}fn path(&self,与:C)->K<C>{let mut path=K::new();if 与>=Q||self.不[与]==亂{return
path;}let mut 丁=与;while self.习[丁]!=亼{path.push(丁);丁=C::from(self.习[丁]);}path.reverse();path}}struct 佺{三:K<L>,不:F,}fn 冦(l:&J,丂:C,丁:C)->P<I>{(1..=l.乆().什()).find(|&丅|l.之(丂,丅).test(丁))}fn
凋(专:&mut J,七:C,丟:C,乂:F,三:&mut Vec<L>,亸:&mut i64,)->M{loop{if 专.丣()==Some(井::亽(七)){return true;}if 专.丒(七).test(丟)&&专.丄(七).test(丟){return true;}let 串=伜::new(专,七,false);let
不=串.不[丟];if 不==亂||*亸+不>乂{return false;}let Some(&丁)=串.path(丟).first()else{return false;};let Some(丅)=冦(专,七,丁)else{return false;};let 丗=L::乐{丅,x:(丁%Y)as
I,y:(丁/Y)as I,};if!专.乖(丗){return false;}*亸+=10*F::from(丅);三.push(丗);}}fn 偑(l:&J,七:C,亥:&[C],乂:F)->P<佺>{let mut 专=l.clone();let mut 三=K::new();let mut 亸=0;for&丟
in 亥{if!凋(&mut 专,七,丟,乂,&mut 三,&mut 亸){return None;}}(亸<=乂).then_some(佺{三,不:亸,})}fn 凲(l:&J,七:C,与:C)->F{let 丵=l.map().valid;let 丒=l.丒(七)&丵;let 偟=|mut 乀:G|loop{let
丆=乀|(乀.丏()&丒);if 丆==乀{return 乀;}乀=丆;};let mut 乀=偟(l.丄(七));let mut 乊=0;while!乀.test(与){let new=乀.丏().世(乀)&丵;if new.is_empty(){return F::MAX/20;}乀=偟(乀|new);乊+=1;}乊}fn
俗(l:&J,与:C,乂:F)->P<佺>{if 乂<0||l.丣().is_some()||与>=Q||l.map().乿.test(与){return None;}let 七=l.両();if l.丒(七).test(与)&&l.丄(七).test(与){return Some(佺{三:K::new(),不:0,});}if
10*凲(l,七,与)>乂{return None;}let mut 丑=偑(l,七,&[与],乂);let 亜=伜::new(l,七,false);let mut 书:K<C> =(l.书()&l.丒(1-七)).iter().filter(|&乷|乷!=与&&亜.不[乷]!=亂).collect();书.sort_by_key(|&乷|(l.map().丛(乷,与),乷));书.truncate(儊);for
乷 in 书{if let Some(並)=偑(l,七,&[乷,与],乂){if 丑.as_ref().is_none_or(|亩|並.不<亩.不){丑=Some(並);}}}丑}const 儉:C=20000;struct 佼{三:K<L>,不:F,且:F,丈:F,交:F,丢:F,丩:F,}struct
侾{且:F,丈:F,交:F,}fn 偾(l:&J,丂:C)->侾{let 丄=l.丄(丂);let 丈=l.丈(丂)&丄;let 丨=倌(l,丈);侾{且:F::from(丄.count()),丈:丨,交:F::from(((l.乌()|l.书())&丄).count()),}}struct 值{七:C,佁:G,习:侾,丢:F,伲:C,乂:F,伵:C,path:K<L>,乢:K<佼>,index:HashMap<但,C,BuildHasherDefault<DefaultHasher>>,}type
但=[个;3];fn 凾(mut 乫:但,丁:C)->但{乫[丁/64]|=1<<(丁%64);乫}impl 值{fn 偪(&mut self,专:&J,二:P<C>,他:但,不:F,)->M{let 一=self;let 七=一.七;let 仄=match 二{None=>专.仴(七),Some(丁)=>G::丁(丁).丏(),}&一.佁;let
仄=仄.世(专.丒(七));let mut 丳=[G::T;3];for 丅 in 1..=专.乆().什(){丳[C::from(丅)-1]=专.之(七,丅);}for 丁 in 仄.iter(){let 亵=C::from(专.乆().什());let Some(丐)=丳[..亵].iter().position(|乗|乗.test(丁))else{continue;};let
丅=丐 as I+1;let 价=10*F::from(丅);if 不+价>一.乂{continue;}if 一.伵>=儉{return false;}一.伵+=1;let mut 丆=专.clone();let 丗=L::乐{丅,x:(丁%Y)as I,y:(丁/Y)as I,};if!丆.乖(丗){continue;}一.path.push(丗);let
伹=凾(他,丁);一.凉(&丆,伹,不+价);let 兴=一.path.len()<一.伲&&丆.丣().is_none();let 冎=!兴||一.偪(&丆,Some(丁),伹,不+价);一.path.pop();if!冎{return false;}}true}fn 凉(&mut self,乛:&J,伹:但,不:F){let
一=self;let 佣=1-一.七;let 于=偾(乛,佣);let 且=一.习.且-于.且;let 丈=一.习.丈-于.丈;if 且<=0&&丈<=0{return;}let 交=一.习.交-于.交;let 丢=乛.丢(一.七)-一.丢;let 刂=乛.丣()==Some(井::亽(一.七));let
丩=if 刂{F::MAX/2}else{3*且+丈+10*交+2*丢-不};if let Some(&丫)=一.index.get(&伹){if 不>=一.乢[丫].不{return;}}let 丷=佼{三:一.path.clone(),不,且,丈,交,丢,丩,};match 一.index.get(&伹){Some(&丫)=>一.乢[丫]=丷,None=>{一.index.insert(伹,一.乢.len());一.乢.push(丷);}}}}fn
偨(l:&J,伲:C,乂:F,丠:C)->K<佼>{乇(l,伲,乂,丠).0}fn 乇(l:&J,伲:C,乂:F,丠:C)->(K<佼>,C){if l.丣().is_some()||伲==0||丠==0{return(K::new(),0);}let 七=l.両();let 佣=1-七;let mut
俽=值{七,佁:l.丒(佣)|l.丒(佣).丏(),习:偾(l,佣),丢:l.丢(七),伲,乂,伵:0,path:K::new(),乢:K::new(),index:HashMap::default(),};俽.偪(l,None,[0;3],0);let 伵=俽.伵;let mut 乢=俽.乢;乢.sort_by(|a,b|b.丩.cmp(&a.丩).then(a.不.cmp(&b.不)));乢.truncate(丠);(乢,伵)}const
伡:F=1000000;const 俀:F=200;fn 俾(l:&J,丂:C)->[F;5]{let 丄=l.丄(丂);let 丈=倌(l,l.丈(丂)&丄);[l.下(丂),3*l.丢(丂),4*F::from(丄.count()),丈,10*F::from((l.书()&丄).count()),]}fn
倌(l:&J,且:G)->F{(1..=3u8).map(|丅|{10*F::from(丅)*F::from((且&l.伽(丅)).count())}).sum()}fn 么(l:&J,丂:C)->F{俾(l,丂).iter().sum()}fn 傋(l:&J,丂:C,乼:G)->F{let 丠=l.下(丂)+l.丢(丂)+俀;側(l,丂,偧(l,丂,乼,U[1-丂],丠),)}fn
傊(l:&J,丂:C,乼:G)->(F,G){let 乂=l.下(丂)+l.丢(丂);let(串,不)=凇(l,丂,乼,乂,U[1-丂],乂+俀,);(側(l,丂,不),串)}fn 側(l:&J,丂:C,不:F)->F{if 不==亂{return F::MIN;}l.下(丂)+l.丢(丂)-不}fn
侢(亴:F)->F{亴.clamp(-俀,0)}fn 冂(l:&J,丂:C,乼:[G;2],)->(F,[F;2]){let 丧=1-丂;偰(l,丂,||{[傋(l,丂,乼[0]),傋(l,丧,乼[1]),]})}fn 偰(l:&J,丂:C,仑:impl FnOnce()->[F;2],)->(F,[F;2]){let
丧=1-丂;match l.丣(){Some(井::亽(函))=>{return(if 函==丂{伡}else{-伡},[0,0])}Some(井::倞)=>return(0,[0,0]),None=>{}}let mut 丩=么(l,丂)-么(l,丧);if 丂==l.両(){let mut 丆=l.clone();丆.伩();if
丆.丣().is_none()&&兮(&丆,丧,true,U[丂],丆.下(丧))!=亂{丩-=伡/2;}}let 仑=仑();(丩+侢(仑[0])-侢(仑[1]),仑)}
