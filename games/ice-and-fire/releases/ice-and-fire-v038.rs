// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type C=usize;type I=u8;type 佮=u16;type O=u32;type Z=u64;type 伿=u128;type 佭=i32;type F=i64;type 乿=f64;type M=bool;type 九=String;type 乮=Instant;type K<T>=Vec<T>;type
P<T>=Option<T>;use std::cell::RefCell;use std::collections::{BTreeMap,BTreeSet,HashMap};use std::collections::hash_map::DefaultHasher;use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::{Arc,OnceLock};use std::time::{Duration,Instant};const
僮:M=true;fn 冃(l:&J,丁:C,佧:F,串:G,严:F)->M{let 七=l.両();let 丱=1-七;let 偸=僮&&严<=l.下(丱)+2*l.丢(丱).max(0);let 伾=G::丁(丁)|G::丁(丁).丏();if!偸&&(伾&串).is_empty(){return
false;}let(x,y)=乭(丁);let mut 乚=l.clone();if!乚.乖(L::亡{x,y}){return false;}if 佦(&乚,七)<佧{return true;}偸&&佐(&乚,丱,false,U[七])>严}const 元:M=false;const 儎:I=2;const
倳:I=1;const 倚:I=2;const 佺:C=0;const 侾:C=2;const 儗:M=false;const 儙:M=false;const 儘:M=false;const 儖:M=false;const 僺:C=4;const 倖:C=5;#[derive(Clone)]enum
丰{仧(L),亸(K<L>),}impl 丰{fn 三(&self)->&[L]{match self{丰::仧(丗)=>std::slice::from_ref(丗),丰::亸(三)=>三,}}}fn 乭(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 偰(l:&J,万:&mut
Vec<丰>){万.clear();if l.两().is_some(){return;}let 七=l.両();let 亳=l.乄().亾();let mut 丳=[G::T;4];for 丅 in 1..=亳{丳[C::from(丅)]=l.义(七,丅);}for 上 in l.事().iter(){let
Some((丌,丅))=l.他(上)else{continue;};let 么=G::丁(上).丏()&丳[C::from(丅)];for 丣 in 么.iter(){let(x,y)=乭(丣);万.push(丰::仧(L::互{丌,x,y}));}}let 下=l.下(七);let 丄=l.丄(七);let
丹=l.仱(七);let 云=match 儎{0=>丹,1=>{let 低=l.map().valid.世(丄).丏()&丄;丹.世(丄)|低}_=>丹.世(丄),};for 丅 in 1..=亳{let 不=10*F::from(丅);if 下<不{break;}let mut 且=云&丳[C::from(丅)];for
冖 in 1..丅{且=且.世(丳[C::from(冖)]);}for 丁 in 且.iter(){let(x,y)=乭(丁);万.push(丰::仧(L::乎{丅,x,y}));}}if 下>=亷{let 丮=l.丒(七)&丹&l.伃();if l.乄().侀(){for 丁 in(丮&l.map().乇).iter(){let(x,y)=乭(丁);万.push(丰::仧(L::仗{x,y}));}}if
l.乄().传(){let 低=l.map().valid.世(l.丒(七)).丏();let 且=(丮&低).世(l.map().乇);let 串=串(l,1-七);let 佧=F::from((串&l.丄(七)).count());let 严=佐(l,1-七,false,U[七]);let 个=if
元{let(仍,侏)=乘(l,七);仍.世(侏)}else{G::T};for 丁 in 且.iter().filter(|&丁|{let 伾=G::丁(丁)|G::丁(丁).丏();!(伾&个).is_empty()||冃(l,丁,佧,串,严)}){let(x,y)=乭(丁);万.push(丰::仧(L::亡{x,y}));}}}let
冂=match 倳{1=>亷,2=>10,_=>F::MAX,};if 下>=冂{let 串=串(l,1-七);let 什=l.map().valid.世(l.丒(七)|l.丒(1-七));for 上 in(l.事()&串).iter(){let Some((丌,丅))=l.他(上)else{continue;};let
么=G::丁(上).丏()&丳[C::from(丅)]&什;let(伇,伈)=乭(上);let 仏=if 倳==1{if l.map().乇.test(上){continue;}L::亡{x:伇,y:伈}}else{L::乎{丅:1,x:伇,y:伈,}};for 丣 in 么.iter(){let(x,y)=乭(丣);万.push(丰::亸(vec![L::互{丌,x,y},仏]));}}}if
倚!=0&&下>=亷&&l.乄().传(){具(l,&丳,万);}if 佺!=0&&下>=20{冾(l,丳[1],下,万);}if 儖{內(l,丳[1],下,万);}for 丷 in 偠(l,倖,下,僺){if 丷.三.len()>1{万.push(丰::亸(丷.三));}}if let Some(严)=俓(l,U[1-七],下){if
严.三.len()>1{万.push(丰::亸(严.三));}}}fn 具(l:&J,丳:&[G;4],万:&mut Vec<丰>){let 七=l.両();let 丱=1-七;let 串=串(l,丱);let 並=l.丒(七);let 丛=l.丒(丱);let 低=丛.丏();let 乇=l.map().乇;for
上 in(l.事()&串&l.丄(七)).iter(){if 乇.test(上){continue;}let Some((丌,丅))=l.他(上)else{continue;};let 免=l.map().业(上,U[丱]);let 么=G::丁(上).丏()&丳[C::from(丅)];let(伇,伈)=乭(上);for
丣 in 么.iter(){let 俉=match 倚{1=>並.test(丣)&&l.map().业(丣,U[丱])>免,2=>並.test(丣)&&低.test(丣),_=>並.test(丣)||(丛.test(丣)&&丣!=U[丱]),};if!俉{continue;}let(x,y)=乭(丣);万.push(丰::亸(vec![L::互{丌,x,y},L::亡{x:伇,y:伈},]));}}}fn
冾(l:&J,俪:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 什=丯.valid.世(l.丒(七)|l.丒(1-七));let 个=什&俪;let 云:K<C> =(l.丄(七).丏()&个).iter().collect();if 云.is_empty(){return;}let
俱=|与:C|{云.iter().copied().min_by_key(|&丁|(丯.业(丁,与),丁))};let mut 俔:K<(C,C)> =K::new();if 儗{for 丟 in 冿(l,&云){if let Some(乌)=俱(丟){俔.push((乌,丟));}}}else{let
与=U[1-七];let mut 倀=云.clone();倀.sort_by_key(|&丁|(丯.业(丁,与),丁));倀.truncate(侾);俔.extend(倀.into_iter().map(|乌|(乌,与)));}let 仑=C::try_from(下/10).unwrap_or(0).min(佺);for(乌,与)in
俔{let mut 严=vec![乌];let mut 仕=G::丁(乌);while 严.len()<仑{let 亊=严[严.len()-1];if 亊==与{break;}let 丆=(G::丁(亊).丏()&个).世(仕).iter().min_by_key(|&丁|(丯.业(丁,与),丁));let
Some(丆)=丆 else{break;};严.push(丆);仕.set(丆);let 三=严.iter().map(|&丁|{let(x,y)=乭(丁);L::乎{丅:1,x,y}}).collect();万.push(丰::亸(三));}if 儘{冒(l,&严,万);}}}fn 冒(l:&J,严:&[C],万:&mut
Vec<丰>){let 七=l.両();let 乌=严[0];let 乻=l.事()&l.丈(七)&G::丁(乌).丏();for 上 in 乻.iter(){let Some((丌,丅))=l.他(上)else{continue;};if!l.义(七,丅).test(乌){continue;}let(x,y)=乭(乌);let
mut 三=vec![L::互{丌,x,y}];for&丁 in&严[1..]{let(x,y)=乭(丁);三.push(L::乎{丅:1,x,y});万.push(丰::亸(三.clone()));}}}fn 冿(l:&J,云:&[C])->K<C>{let 七=l.両();let 丯=l.map();let(丼,丶)=侎(l);let
並:K<C> =l.丈(七).iter().collect();let 丛:K<C> =l.丈(1-七).iter().collect();let 侍=|丟:C|{云.iter().map(|&丁|丯.业(丁,丟)).min().unwrap_or(I::MAX)};let 兜=|丟:C|{let 串=侍(丟);並.iter().any(|&代|{let
d=丯.业(代,丟);d<=串&&丛.iter().all(|&丱|d<丯.业(丱,丟))})};let 俬=|丟:C|{儙&&(l.丒(1-七).test(丟)||丛.iter().any(|&丱|丯.业(丱,丟)<侍(丟)))};let 个=|且:G|->K<C>{let mut 交:K<C> =且.世(l.丒(七)).iter().filter(|&丟|侍(丟)!=I::MAX&&!兜(丟)&&!俬(丟)).collect();交.sort_by_key(|&丟|(侍(丟),丟));交};let
mut 交=个(丶);if 交.is_empty(){交=个(丼);}交.truncate(侾);交}fn 兟(l:&J)->K<C>{let 七=l.両();let 丯=l.map();let(丼,丶)=侎(l);let 丄=l.丄(七);let 並=l.丒(七);let 串=串(l,1-七);let
丛:K<C> =l.丈(1-七).iter().collect();let 偭=|丁:C|{丄.iter().map(|a|丯.业(a,丁)).min().unwrap_or(I::MAX)};let mut 且:K<C> =(丼|丶).iter().filter(|&丁|{if 並.test(丁){丄.test(丁)&&串.test(丁)}else{!l.丒(1-七).test(丁)&&丛.iter().any(|&e|丯.业(e,丁)<偭(丁))}}).collect();且.sort_by_key(|&丁|(I::from(!丶.test(丁)),偭(丁),丁));且.truncate(
2*侾);且}fn 內(l:&J,俪:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 什=丯.valid.世(l.丒(七)|l.丒(1-七));let 个=什&俪;let 丄=l.丄(七);let 丮=丄&l.伃();let 冕=if 佺==0{3}else{佺};for
丁 in 兟(l){if!l.丒(七).test(丁){let 乌=(丄.丏()&个).iter().min_by_key(|&c|(丯.业(c,丁),c));if let Some(乌)=乌{let mut 严=vec![乌];let mut 仕=G::丁(乌);while 严[严.len()-1]!=丁&&严.len()<冕{let
亊=严[严.len()-1];let 丆=(G::丁(亊).丏()&个).世(仕).iter().min_by_key(|&c|(丯.业(c,丁),c));let Some(丆)=丆 else{break;};严.push(丆);仕.set(丆);}let 不=10*F::try_from(严.len()).unwrap_or(F::MAX);if
严.len()>=2&&严[严.len()-1]==丁&&不<=下{let 三=严.iter().map(|&c|{let(x,y)=乭(c);L::乎{丅:1,x,y}}).collect();万.push(丰::亸(三));}}}if 下>=亷&&l.乄().传(){let 乇=(G::丁(丁)|G::丁(丁).丏())&丮;for
乷 in 乇.世(丯.乇).iter(){let(x,y)=乭(乷);万.push(丰::仧(L::亡{x,y}));}}}}const 倪:I=2;const 儴:F=5;fn 乻(l:&J,丂:C)->G{俰(l,丂,倪)}fn 俰(l:&J,丂:C,上:I)->G{let mut 乻=G::T;if
上>3{return 乻;}for 丅 in 上.max(1)..=3{乻|=l.伺(丅);}乻&l.丈(丂)&l.丄(丂)}fn 串(l:&J,乆:C)->G{let 丿=l.下(乆)+l.丢(乆);冷(l,乆,乻(l,乆),丿)}fn 仌(l:&J,丂:C)->G{串(l,1-丂)&l.丄(丂)}fn
佦(l:&J,丂:C)->F{F::from(仌(l,丂).count())}const 倩:F=4;fn 军(且:F)->F{且/倩}fn 乊(l:&J,丂:C,仌:G)->F{let 丄=l.丄(丂);let 乊=(l.乊()&丄).世(仌);let 且=F::from(丄.count());let
俎=if l.乜()<=僚{且/僙+僘}else{军(且)};俎*F::from(乊.count())}const 僚:O=15;const 僘:F=6;const 僙:F=倩;const 儠:F=2;const 佻:I=1;const 倲:I=3;const 儡:I=6;fn 册(仯:I,丹:I,伅:I,d:I)->I{match
仯{0=>4,1 if d<=丹=>4,1=>0,_ if d<=丹=>4,_ if d>=伅=>0,_=>(4*O::from(伅-d)/O::from(伅-丹))as I,}}fn 僈(l:&J,丂:C)->F{let 丄=l.丄(丂);let 丱=if 佻==0{G::T}else{l.丄(1-丂)};let[a,b,c]=丄.佫();let[e,f,g]=丱.佫();let
mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^丂 as Z).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let
丐=(hash as C)&(偁-1);兄.with(|俐|{let mut 俐=俐.borrow_mut();let 价=&mut 俐[丐];if 价.0==丄&&价.1==丱&&价.2==丂 as I+1{return 价.3;}let 丫=if 佻==0{凪(丄,U[丂])}else if 佻==1{let
丵=l.map().valid;let mut 丹=丱&丵;for _ in 0..倲{丹=(丹|丹.丏())&丵;}凩(丄,U[丂],丹)}else{let d=乀(l,丱);let mut 乧=[0u8;Q];for(w,&么)in 乧.iter_mut().zip(d.iter()){*w=册(佻,倲,儡,么);}僉(丄,U[丂],&乧)};*价=(丄,丱,丂
as I+1,丫);丫})}const 偁:C=1<<15;thread_local!{static 兄:std::cell::RefCell<K<(G,G,I,F)>> =std::cell::RefCell::new(vec![(G::T,G::T,0,0);偁]);}fn 冱(丄:G)->G{let
n=丄.価();let s=丄.侢();let e=丄.傦();let w=丄.傧();let 冟=e.価();let 冠=w.価();let 凂=e.侢();let 凒=w.侢();let 冋=[n&冟&e,e&凂&s,s&凒&w,w&冠&n];let 以=|a:G,b:G|(a|b).世(a&b);let
偃=|[a,b,c,d]:[G;4]|{let(傠,偐)=(以(a,b),a&b);let(傡,偒)=(以(c,d),c&d);let t=傠&傡;let 偑=以(偐,偒);(以(傠,傡),以(偑,t),(偐&偒)|(t&偑))};let(内,側,円)=偃([n,e,s,w]);let(公,偤,六)=偃(冋);let
偊=公.世(内);let 僋=以(側,偤);let 兡=以(僋,偊);let 兎=偤.世(側)|偊.世(僋);let 兢=以(以(円,六),兎);丄&(兡|兢)}fn 凩(丄:G,乵:C,丹:G)->F{if!丄.test(乵){return 0;}let 乶=丄.count();let mut 买=0i64;let
mut 仑=0i64;for v in(冱(丄)&丹).iter(){if v==乵{continue;}let 乲=丄.世(G::丁(v));let mut 亇=G::丁(乵);loop{let 丆=(亇|亇.丏())&乲;if 丆==亇{break;}亇=丆;}let 丷=F::from(乶-1-亇.count());if
丷>0{买+=4;仑=仑.max(4*丷);}}(买+仑)/4}fn 凪(丄:G,乵:C)->F{僉(丄,乵,&[4;Q])}fn 僉(丄:G,乵:C,乧:&[I;Q])->F{struct 佀<'a>{乧:&'a[I;Q],丄:G,亖:[I;Q],乴:[I;Q],size:[I;Q],仹:I,买:F,仑:F,}fn
伕(d:&mut 佀<'_>,v:C)->I{d.仹+=1;let 亖=d.仹;d.亖[v]=亖;let mut 乴=亖;let mut 俻=1u8;let mut 丷=0u8;for w in(G::丁(v).丏()&d.丄).iter(){if d.亖[w]==0{let 傶=伕(d,w);俻+=傶;乴=乴.min(d.乴[w]);if
d.乴[w]>=亖{丷+=傶;}}else{乴=乴.min(d.亖[w]);}}d.乴[v]=乴;d.size[v]=俻;if 丷>0&&d.亖[v]>1{let w=F::from(d.乧[v]);d.买+=w;d.仑=d.仑.max(w*F::from(丷));}俻}if!丄.test(乵){return
0;}let mut d=佀{乧,丄,亖:[0;Q],乴:[0;Q],size:[0;Q],仹:0,买:0,仑:0,};伕(&mut d,乵);(d.买+d.仑)/4}fn 凄(l:&J,丂:C)->F{儠*(僈(l,1-丂)-僈(l,丂))}fn 偡(l:&J,丂:C)->F{if l.下(丂)+l.丢(丂)>=0{return
0;}倈(l,l.丈(丂)&l.丄(丂))}const 價:F=15;const 儽:[F;2]=[3,1];const 儻:[F;2]=[4,20];fn 凐(l:&J,丂:C)->[F;2]{let 丈=l.丈(丂)&l.丄(丂);[2,3].map(|丅|F::from((丈&l.伺(丅)).count()))}fn
債(l:&J,丂:C)->F{let[傿,凛]=凐(l,丂);let 偋=|丅:C|(3-儽[丅])*儻[丅];-價*傿+偋(0)*傿+偋(1)*凛}const 僭:F=0;const 僰:F=2;const 僯:F=100;fn 傫(亲:F)->F{if 亲<0{return 0;}僭+僰*亲.min(僯)/2}const
侻:I=2;const 倦:F=2;const 倥:F=4;const 僲:I=3;fn 仞(l:&J,丂:C)->F{if 倦==0{return 0;}let 丵=l.map().valid;let mut 丈=G::T;for 丅 in 1..=僲.min(3){丈|=l.伺(丅);}let 丈=丈&l.丈(丂)&l.丄(丂);let
mut 令=丵.世(l.丒(丂));let mut 亭=G::T;let mut 么=0;for 业 in 1..=倥{令=(令|令.丏())&丵;let 亱=(丈&令).世(亭);么+=(业-1)*F::from(亱.count());亭|=亱;}么+=倥*F::from(丈.世(亭).count());倦*么}const
儩:F=2;const 儦:O=9;const 儥:F=3;const 儧:M=false;const 儨:F=0;fn 侤(l:&J,丂:C)->F{凑(l,丂,(儩,儦,儥,儧,儨),)}fn 凑(l:&J,丂:C,(丞,上,京,仏,傒):(F,O,F,M,F),)->F{if 丞==0||l.乜()<上{return
0;}let 丵=l.map().valid;let mut 丈=l.丈(丂)&l.丄(丂)&l.伺(1);if 仏{let mut 丹=l.丈(1-丂);for _ in 0..2{丹=(丹|丹.丏())&丵;}丈=丈.世(丹);}if 丈==G::T{return 0;}let 傹=l.义(丂,1).世(l.丒(丂));let
冼=l.丒(丂)|傹;let mut 令=傹;let mut 亭=G::T;let mut 么=0;let mut 傓=0;for 业 in 1..京{令=(令|令.丏())&冼;let 亱=(丈&令).世(亭);么+=(业-1)*F::from(亱.count());if 业==1&&傒!=0&&丂==l.両(){傓=F::from((亱&l.事()).count());}亭|=亱;}么+=(京-1)*F::from(丈.世(亭).count());丞*么+傒*傓}const
偀:F=8;fn 乘(l:&J,丂:C)->(G,G){let 丄=l.丄(丂);let 仍=丄&l.丒(1-丂).丏();let 书=l.书()&丄;(仍,仍&(书|书.丏()))}fn 僅(l:&J,丂:C)->F{if 偀==0{return 0;}偀*F::from(乘(l,丂).1 .count())}const
侷:F=0;const 倢:I=1;const 倣:F=4;const 侸:F=0;const 倡:F=0;const 僤:O=14;const 僣:F=2;const 倿:F=0;const 兂:O=14;fn 伖(l:&J,丂:C)->F{if 倿==0||l.乜()>兂{return 0;}let
並=乀(l,l.丄(丂));let 丛=乀(l,l.丄(1-丂));let mut 伎=0;for c in l.map().valid.iter(){match 並[c].cmp(&丛[c]){std::cmp::Ordering::Less=>伎+=1,std::cmp::Ordering::Greater=>伎-=1,std::cmp::Ordering::Equal=>{}}}倿*伎}struct
値{valid:G,丼:G,丶:G,}thread_local!{static 僥:std::cell::RefCell<P<値>> =const{std::cell::RefCell::new(None)};}fn 侎(l:&J)->(G,G){僥.with(|丁|{let mut 乑=丁.borrow_mut();let
丵=l.map().valid;if 乑.as_ref().is_none_or(|z|z.valid!=丵){let 伓=伓(l);let mut 丼=G::T;for c in 丵.iter(){if 伓[c]<=僣{丼.set(c);}}*乑=Some(値{valid:丵,丼,丶:伍(l),});}乑.as_ref().map_or((G::T,G::T),|z|(z.丼,z.丶))})}fn
侏(l:&J,丂:C)->G{let 丄=l.丄(丂);let 书=l.书()&丄;(书|书.丏())&丄}fn 丟(l:&J,丂:C)->F{if(侷==0&&倣==0&&侸==0&&倡==0)||l.乜()>僤{return 0;}let(丼,丶)=侎(l);let mut 乶=0;if 侷!=0{let
並=乀(l,l.丄(丂));let 丛=乀(l,l.丄(1-丂));let mut 伎=0;for c in 丼.iter(){let(a,b)=(並[c],丛[c]);if a!=I::MAX&&a.saturating_add(倢)<=b{伎+=1;}else if b!=I::MAX&&b.saturating_add(倢)<=a{伎-=1;}}乶+=侷*伎;}let
丝=|乗:G|F::from(乗.count());let(乁,丛)=(l.丄(丂),l.丄(1-丂));乶+=倣*(丝(乁&丼)-丝(丛&丼));if 侸!=0{乶+=侸*(丝(侏(l,丂)&丼)-丝(侏(l,1-丂)&丼));}乶+=倡*(丝(乁&丶)-丝(丛&丶));乶}const 倝:F=4;const
倜:F=0;const 僟:F=4;const 僠:O=12;fn 养()->[G;2]{static 僞:std::sync::OnceLock<[G;2]> =std::sync::OnceLock::new();*僞.get_or_init(兼)}fn 兼()->[G;2]{let mut 万=[G::T;2];for
c in 0..Q{let(x,y)=((c%Y)as F,(c/Y)as F);if x-y>=倝{万[0].set(c);}else if y-x>=倝{万[1].set(c);}}万}fn 僇(l:&J,丂:C)->F{let[a,b]=养();let 丄=l.丄(丂);F::from((丄&a).count().min((丄&b).count())).min(僟)}fn
兺(l:&J,丂:C)->F{if 倜==0||l.乜()>僠{return 0;}倜*(僇(l,丂)-僇(l,1-丂))}const 倸:C=17;const 充:[F;倸]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn
亦(侥:F,伻:F)->F{if 伻==100{侥}else{侥*伻/100}}fn 兲(l:&J,丂:C)->F{关(l,丂,&充)}#[inline(always)]fn 关(l:&J,丂:C,w:&[F;倸])->F{let 乻=[俰(l,丂,侻),俰(l,1-丂,侻),];let 偮=倪==侻;let
mut 俶=[G::T;2];let(丨,仐)=if 偮{偨(l,丂,||{let(並,冨)=傂(l,丂,乻[0]);let(丛,凙)=傂(l,1-丂,乻[1]);俶=[冨,凙];[並,丛]})}else{兴(l,丂,乻)};let 催=傫(仐[0])-傫(仐[1]);if l.两().is_some(){return
丨+催;}let mut 丨=丨+亦(催,w[6]);if w[..6].iter().any(|&x|x!=100){let 並=俺(l,丂);let 丛=俺(l,1-丂);for i in 0..5{let 伏=並[i]-丛[i];丨+=亦(伏,w[i])-伏;}let 傘=侜(仐[0])-侜(仐[1]);丨+=亦(傘,w[5])-傘;}let(並,丛)=if
偮{(俶[1]&l.丄(丂),俶[0]&l.丄(1-丂),)}else{(仌(l,丂),仌(l,1-丂))};let 佧=F::from(丛.count())-F::from(並.count());丨-侤(l,丂)+侤(l,1-丂)+亦(-2*偡(l,丂)+2*偡(l,1-丂),w[7])+亦(凄(l,丂),w[8])+亦(債(l,丂)-債(l,1-丂),w[9],)+亦(-仞(l,丂)+仞(l,1-丂),w[10])+亦(儴*佧/4,w[11])+亦(乊(l,丂,並)-乊(l,1-丂,丛),w[12],)+亦(僅(l,丂)-僅(l,1-丂),w[13])+亦(丟(l,丂),w[14])+亦(
伖(l,丂),w[15])+亦(兺(l,丂),w[16])}struct 佈{侩:佉,丈:K<(O,C,[I;亪])>,}impl 佈{fn new(l:&J)->佈{let 侩=佉::new(l);let 丈=l.事().iter().filter_map(|丁|{let(丌,_)=l.他(丁)?;let
乪=侩.key(l,丁)?;Some((丌,丁,伳(&乪)))}).collect();佈{侩,丈}}fn 偽(&self,l:&J,亂:&丰)->P<(乞,[I;亪])>{let 丰::仧(L::互{丌,x,y})=亂 else{return None;};let&(_,上,p)=self.丈.iter().find(|u|u.0==*丌)?;let
丣=C::from(*y)*Y+C::from(*x);Some((self.侩.kind(l,上,丣),p))}fn 伳(&self,l:&J,亂:&丰)->I{self.偽(l,亂).map_or(0,|(乺,p)|p[乺 as C])}fn filter(&self,l:&J,k:C,也:&mut
Vec<丰>){也.retain(|亂|match self.偽(l,亂){Some((乺,p))=>{let 为=冔(&p);为.is_empty()||为.iter().take(k).any(|&亨|亨==乺)}None=>true,});}}const 佰:C=1;const 儓:C=0;const
倘:P<C> =None;const 僗:乿=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亘{伜,佳,倞,}#[derive(Clone,Copy)]struct 佸{产:O,亚:C,仵:C,伊:亘,free:M,}const 儅:乿=1000.0;const
僡:伿=50;const 僷:乿=4000.0;const 僶:P<佸> =Some(佸{产:100,亚:2,仵:2,伊:亘::伜,free:true,});const 儂:C=8*佰;const 儒:C=3*佰;const 僻:C=32*佰;const 儔:Z=300*佰 as Z;const 僖:乿=0.75;const
僪:P<O> =Some(7);const 僨:M=false;const 僧:F=10;const 僩:O=6;const 係:P<C> =None;const 促:M=false;const 儹:O=7;#[derive(Clone,Copy)]struct 乨{乫:P<乮>,举:P<乮>,乡:P<乮>,亜:Z,}#[derive(Default)]struct
佽{三:K<L>,俙:C,介:Z,东:C,丬:C,偖:C,亰:C,丨:P<F>,乔:M,傱:M,仳:C,}const 允:M=true;#[derive(Clone)]struct 井{三:K<L>,佒:F,}struct 仛{三:K<L>,end:J,first:P<Z>,丘:P<K<井>>,}type
众=HashMap<Z,F,BuildHasherDefault<DefaultHasher>>;struct 伛{七:C,亍:M,limit:乨,介:Z,伪:众,件:P<K<丰>>,侣:M,乣:P<份>,伥:(C,C),}const 便:F=0;const 們:M=true;const 僐:M=false;const
倐:P<I> =None;fn 兓(l:&J,东:&[井],万:&mut Vec<丰>){if!們&&倐.is_none(){return;}let 仵=东.iter().map(|乥|乥.三.as_slice());兔(l,仵,(們,僐,倐),万,);}fn 兔<'a>(l:&J,仵:impl Iterator<Item=&'a[L]>,(书,丏,丅):(M,M,P<I>),万:&mut
Vec<丰>,){let 七=l.両();let 乁=l.丄(七);let mut 何=G::T;for 乥 in 仵{for 丗 in 乥{if let L::乎{x,y,..}|L::互{x,y,..}=*丗{let 丁=C::from(y)*Y+C::from(x);if 乁.test(丁){何|=G::丁(丁);}}}}if
何.is_empty(){return;}let 丮=l.伃()&乁;let 下=l.下(七);let 傚=|丗:L,万:&mut Vec<丰>|{if!万.iter().any(|a|a.三()==[丗]){万.push(丰::仧(丗));}};if 书&&下>=亷&&l.乄().传(){let mut
且=何;if 丏{且|=何.丏();}for 丁 in(且&丮).世(l.map().乇).iter(){let(x,y)=乭(丁);傚(L::亡{x,y},万);}}if let Some(丅)=丅.filter(|&丅|丅<=l.乄().亾()){if 下>=10*F::from(丅){for 丁
in(何&丮).iter(){let(x,y)=乭(丁);傚(L::乎{丅,x,y},万);}}}}fn 俋(l:&mut J,三:&[L])->M{三.iter().all(|&丗|l.乖(丗))}fn 乪(三:&[L])->Z{let mut hash:Z=0xcbf29ce484222325;for
丗 in 三{let(乺,a,b,c)=match*丗{L::互{丌,x,y}=>(1,Z::from(丌),x,y),L::乎{丅,x,y}=>(2,Z::from(丅),x,y),L::仗{x,y}=>(3,0,x,y),L::亡{x,y}=>(4,0,x,y),};let 伽=乺|a<<8|Z::from(b)<<40|Z::from(c)<<48;hash=(hash^伽).wrapping_mul(0x0100000001b3);}hash}fn
使(乓:&J,乥:&[L])->J{let mut 丆=乓.clone();丆.伦();for&丗 in 乥{丆.乖(丗);}丆.伦();丆}fn 佛(l:&J)->P<K<L>>{let 七=l.両();let 与=U[1-七];let 似=|乃:&J|乃.两()==Some(亓::亻(七));for
丁 in l.事().iter(){if l.map().业(丁,与)!=1{continue;}let Some((丌,_))=l.他(丁)else{continue;};let(x,y)=乭(与);let 丗=L::互{丌,x,y};let mut 乃=l.clone();if 乃.乖(丗)&&似(&乃){return
Some(vec![丗]);}}let 严=俓(l,与,l.下(七))?;let mut 乃=l.clone();(俋(&mut 乃,&严.三)&&似(&乃)).then_some(严.三)}fn 傴(l:&J,丂:C,临:F)->M{let 不=偞(l,丂,l.丈(丂),U[1-丂]);不!=亁&&l.下(丂)+临*l.丢(丂)>=不}fn
傳(l:&J)->M{let 七=l.両();if 便==0||l.两().is_some(){return false;}let mut 丆=l.clone();丆.伦();let 佦=丆.两().is_none()&&佐(&丆,1-七,true,U[七])<=丆.下(1-七);!佦&&傴(l,七,便)}impl
伛{fn 偍(&self,乓:&J)->M{self.侣&&乓.两()!=Some(亓::亻(self.七))&&!傴(乓,self.七,便)}fn 亵(&self)->M{self.介>=self.limit.亜||self.limit.乫.is_some_and(|t|乮::now()>=t)}fn
丨(&mut self,乓:&J,东:&[井],俏:F)->F{self.介+=1;self.依(乓,东,俏)}fn 依(&self,乓:&J,东:&[井],俏:F)->F{if 乓.两()==Some(亓::亻(self.七)){return 伝;}if 东.is_empty(){return self.value(乓);}let
mut 侫=F::MAX;for 乥 in 东{侫=侫.min(self.value(&使(乓,&乥.三)));if 侫<=俏{break;}}侫}fn value(&self,l:&J)->F{let 位=兲(l,self.七);match&self.乣{Some(乣)if l.两().is_none()=>位+乣.侥(l,self.七),_=>位,}}fn
亐(&self,乵:&J,丽:&J)->P<佈>{let 冢=(係.is_some()||促)&&!self.亍&&乵.乜()>=儹;冢.then(||佈::new(丽))}fn 偄(&self,也:&mut Vec<丰>){if let Some(乣)=&self.乣{for 侚 in&乣.仳{也.push(丰::亸(侚.clone()));}}}#[allow(clippy::too_many_arguments)]fn
冬(&mut self,丽:&J,伤:F,也:&[丰],为:&[(F,C)],亄:&mut[M],东:&[井],伧:&mut 众,俩:M,)->(P<(C,J,F)>,M){let mut 丑=None;let mut 侂=伤;for&(侖,丐)in 为{if 亄[丐]{continue;}if 俩&&侖!=F::MAX&&侖<=侂-伤{return(丑,true);}if
self.亵(){return(丑,false);}亄[丐]=true;let 三=也[丐].三();let mut 丆=丽.clone();if!俋(&mut 丆,三)||self.偍(&丆){伧.insert(乪(三),F::MIN/4);continue;}let 丨=self.丨(&丆,东,侂);伧.insert(乪(三),丨-伤);if
丨>侂{侂=丨;丑=Some((丐,丆,丨));}}(丑,false)}fn 侄(&mut self,乵:&J,东:&[井],佌:&[Z],兗:M)->仛{let 一=self;let mut 些=None;let mut 丽=乵.clone();let mut 三=K::new();let mut
伤=一.丨(&丽,东,F::MIN);let mut 伧=众::default();let mut 也=K::new();let mut 为=K::new();while 丽.两().is_none()&&!一.亵(){if 三.is_empty()&&兗{match&一.件{Some(件)=>也.clone_from(件),None=>{偰(&丽,&mut
也);if let Some(乣)=一.乣.as_ref().filter(|g|g.傍){也.push(丰::亸(乣.丙.clone()));}一.偄(&mut 也);一.件=Some(也.clone());}}}else{偰(&丽,&mut 也);一.偄(&mut 也);}兓(&丽,东,&mut
也);let 亐=一.亐(乵,&丽);if let(Some(亐),Some(k))=(&亐,係){亐.filter(&丽,k,&mut 也);}为.clear();for(丐,亂)in 也.iter().enumerate(){let k=乪(亂.三());let 侖=伧.get(&k).or(一.伪.get(&k)).copied();为.push((侖.unwrap_or(F::MAX),丐));}match
亐.as_ref().filter(|_|促){Some(亐)=>{let 備:K<I> =也.iter().map(|a|亐.伳(&丽,a)).collect();为.sort_by(|a,b|{(b.0 .cmp(&a.0)).then(備[b.1].cmp(&備[a.1])).then(a.1
.cmp(&b.1))});}None=>为.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1))),}let mut 亄=vec![false;也.len()];if 三.is_empty(){for(丐,亂)in 也.iter().enumerate(){亄[丐]=佌.contains(&乪(亂.三()));}}let
mut 丑=None;for 俩 in[true,false]{let(乢,凇)=一.冬(&丽,伤,&也,&为,&mut 亄,东,&mut 伧,俩,);丑=乢;if 丑.is_some()||!凇{break;}}let Some((丐,丆,丨))=丑 else{break;};if 三.is_empty(){些=Some(乪(也[丐].三()));}三.extend_from_slice(也[丐].三());丽=丆;伤=丨;}for(k,乛)in
伧{let 偵=一.伪.entry(k).or_insert(乛);*偵=(*偵).max(乛);}仛{三,end:丽,first:些,丘:None,}}fn 仵(&self,乓:&J)->K<K<L>>{let mut 丆=乓.clone();丆.伦();let mut 万=K::new();if
丆.两().is_some(){return 万;}let 亍=丆.両();let 下=丆.下(亍);if let Some(严)=俓(&丆,U[self.七],下){万.push(严.三);}for 丷 in 偠(&丆,倖+儓,下,儒){万.push(丷.三);}let mut 偲=K::new();冁(&丆,&mut
偲);万.push(偲);let mut 丛=伛{七:亍,亍:true,limit:乨{亜:儔,..self.limit},介:0,伪:众::default(),件:None,侣:false,乣:None,伥:(0,0),};万.push(丛.侄(&丆,&[],&[],true).三);万.retain(|三|!三.is_empty());万}fn
偆(&self,乓:&J)->K<井>{self.仵(乓).into_iter().map(|三|{let 佒=self.value(&使(乓,&三));井{三,佒}}).collect()}fn 亰(&mut self,乵:&J,亂:&丰,东:&[井])->P<仛>{let mut 乚=乵.clone();if!俋(&mut
乚,亂.三())||self.偍(&乚){return None;}self.介+=1;let 乲=self.侄(&乚,东,&[],false);let mut 三=亂.三().to_vec();三.extend_from_slice(&乲.三);Some(仛{三,end:乲.end,first:Some(乪(亂.三())),丘:None,})}fn
佗(&self,丙:&仛,东:&[井])->F{let 丨=self.依(&丙.end,东,F::MIN);match&丙.丘{Some(丘)if!丘.is_empty()=>丨.min(self.依(&丙.end,丘,F::MIN)),_=>丨,}}}impl 伛{fn 入(&mut self,丬:&[仛],予:&[P<F>],东:&[井],(乽,争):(P<C>,C),丠:乨,乔:&mut
五,)->P<C>{let 乽=乽?;let 凁=|丐:C|予[丐].unwrap_or(F::MIN);let mut 为:K<C> =(0..丬.len()).collect();为.sort_by_key(|&丐|std::cmp::Reverse(凁(丐)));let mut 亚:K<C> =为.into_iter().take(争).collect();if!亚.contains(&乽){亚.push(乽);}let
mut 亽:K<K<J>> =K::new();for&丐 in&亚{let 丙=&丬[丐];let mut 傭=K::new();if 丙.end.两().is_none(){let mut 乐:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乥 in
东.iter().chain(丘){if!乐.contains(&乥.三.as_slice()){乐.push(&乥.三);傭.push(使(&丙.end,&乥.三));}}}亽.push(傭);}let 乶:C=亽.iter().map(K::len).sum();self.伥=(亚.len(),乶);let
mut 乱=乶;let mut 丑:P<(F,M,C)> =None;for(乤,&丐)in 亚.iter().enumerate(){let mut 乡=if 亽[乤].is_empty(){self.佗(&丬[丐],东)}else{F::MAX};for 伊 in&亽[乤]{let 丫=self.冎(伊,丠,乱,乔);乱-=1;乡=乡.min(丫);}let
乪=(乡,丐==乽,std::cmp::Reverse(乤));let 俍=丑.is_none_or(|(d,t,r)|乪>(d,t,std::cmp::Reverse(r)));if 俍{丑=Some((乡,丐==乽,乤));}}丑.map(|(_,_,乤)|亚[乤])}fn 冎(&self,l:&J,丠:乨,乱:C,乔:&mut
五,)->F{if l.两().is_some(){return self.value(l);}let 产=乱.max(1);let 伮=match 丠.乡{Some(乡)=>{let 二=乮::now();let 伔=乡.saturating_duration_since(二).div_f64(产
as 乿);乨{乫:Some(二+伔.mul_f64(0.6)),举:Some(二+伔),乡:None,亜:Z::MAX,}}None=>乨{乫:None,举:None,乡:None,亜:(丠.亜/产 as Z).max(1),},};let 丸=倅(l,伮,乔,None,(None,None));丸.丨.unwrap_or_else(||self.value(l))}}fn
冐(丠:乨,产:O)->乨{let 二=乮::now();let 伏=乿::from(产)/100.0;let 丷=|t:乮|二+t.saturating_duration_since(二).mul_f64(伏);乨{乫:丠.乫.map(丷),举:丠.举.map(丷),乡:None,亜:(伿::from(丠.亜)*伿::from(产)/100).max(1)as
Z,}}impl 伛{fn 冑(&self,丬:&[仛],予:&[P<F>],东:&[井],(乽,乳):(P<C>,佸),(从,乔):(乨,&mut 五),)->P<C>{let 乽=乽?;let 亲=Duration::from_secs_f64(僷/1e6*侦().min(100.0),);let
从=乨{举:从.举.map(|举|举.checked_sub(亲).unwrap_or(举)),..从};let 乺=if 乳.伊==亘::佳{亘::佳}else{亘::伜};let mut 为:K<C> =(0..丬.len()).filter(|&丐|丐!=乽&&予[丐].is_some()).collect();为.sort_by_key(|&丐|std::cmp::Reverse(予[丐]));let
亚:K<C> =std::iter::once(乽).chain(为).take(乳.亚.max(1)).collect();let mut 亽:K<K<J>> =K::new();for&丐 in&亚{let 丙=&丬[丐];let mut 仓:K<(F,J)> =K::new();if 丙.end.两().is_none(){let
mut 乐:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乥 in 东.iter().chain(丘){if!乐.contains(&乥.三.as_slice()){乐.push(&乥.三);let 乚=使(&丙.end,&乥.三);仓.push((self.value(&乚),乚));}}}仓.sort_by_key(|(佒,_)|*佒);仓.truncate(乳.仵.max(1));亽.push(仓.into_iter().map(|(_,乚)|乚).collect());}let
乶:C=亽.iter().map(K::len).sum();let 凢=if 乳.free{伿::from(从.亜)*僡/100}else{伿::from(从.亜)*伿::from(100-乳.产.min(100))/100};let 冚=Duration::from_secs_f64(儅/1e6*侦().min(100.0),);let
兮=(凢/乶.max(1)as 伿).max(1)as Z;let mut 乱=乶;let mut 丑:P<(F,M,C)> =None;for(乤,&丐)in 亚.iter().enumerate(){let mut 乡=if 亽[乤].is_empty(){self.佗(&丬[丐],东)}else{F::MAX};let
偫=|乱:C|match 从.举{Some(举)if 乳.free=>{举.saturating_duration_since(乮::now()).div_f64(乱.max(1)as 乿)>=冚}_=>true,};let mut 乺=乺;let mut 偘=true;if 乳.free&&乺==亘::伜&&!亽[乤].is_empty()&&!偫(乱){if
乳.伊==亘::倞{乺=亘::佳;}else if 乤==0{return None;}else{乱-=亽[乤].len();continue;}}for 伊 in&亽[乤]{if 从.举.is_some_and(|举|乮::now()>=举){return 丑.map(|(_,_,乤)|亚[乤]);}if
乺==亘::伜&&!偫(乱){偘=false;乱-=1;continue;}let mut 伮=乨{乫:None,举:None,乡:None,亜:兮,};if let Some(举)=从.举{let 二=乮::now();let 伔=举.saturating_duration_since(二).div_f64(乱.max(1)as
乿);let 乫=if 乺==亘::伜{0.6}else{0.9};伮.乫=Some(二+伔.mul_f64(乫));伮.举=Some(二+伔);伮.亜=Z::MAX;}let 丫=self.冏(伊,乺,伮,乔);乱-=1;乡=乡.min(丫);}if!偘{if 乤==0{return None;}continue;}let
乪=(乡,丐==乽,std::cmp::Reverse(乤));let 俍=丑.is_none_or(|(d,t,r)|乪>(d,t,std::cmp::Reverse(r)));if 俍{丑=Some((乡,丐==乽,乤));}}丑.map(|(_,_,乤)|亚[乤])}fn 冏(&self,l:&J,乺:亘,丠:乨,乔:&mut
五)->F{if l.两().is_some(){return self.value(l);}match 乺{亘::伜=>{let 丸=倅(l,丠,乔,None,(None,None));丸.丨.unwrap_or_else(||self.value(l))}亘::佳|亘::倞=>{if 佛(l).is_some(){return
伝;}let mut 久=伛{七:self.七,亍:false,limit:丠,介:0,伪:众::default(),件:None,侣:傳(l),乣:None,伥:(0,0),};let 丙=久.侄(l,&[],&[],true);久.依(&丙.end,&[],F::MIN)}}}}fn 偾(丬:&[仛],乓:&J)->P<K<井>>{丬.iter().find(|p|p.丘.is_some()&&p.end.净(乓)).and_then(|p|p.丘.clone())}fn
冹(乢:&[井],东:&mut Vec<井>)->M{let 习:K<_> =东.iter().map(|r|r.三.clone()).collect();for 乥 in 乢{if 东.iter().any(|r|r.三==乥.三){continue;}东.push(乥.clone());}东.sort_by_key(|乥|乥.佒);东.truncate(儂);东.iter().map(|r|&r.三).ne(&习)}fn
倄(l:&J,丠:乨,乔:&mut 五)->佽{傺(l,丠,乔,None)}fn 傺(l:&J,丠:乨,乔:&mut 五,乣:P<份>,)->佽{倅(l,丠,乔,乣,(倘,僶))}fn 倅(l:&J,丠:乨,乔:&mut 五,乣:P<份>,(乡,乳):(P<C>,P<佸>),)->佽{let 七=l.両();let
mut 丸=佽::default();if l.两().is_some(){return 丸;}if let Some(三)=佛(l){丸.三=三;丸.丨=Some(伝);return 丸;}let 丩=|产:乿|match(丠.乫,丠.举){(Some(乫),Some(举))=>Some(乫+(举-乫).mul_f64(产)),_=>None,};if
僪.is_some_and(|丕|l.乜()>=丕){乔.end();}if 乔.冰(l){let 三=乔.丕(l,丩(0.4));let 兖=三.iter().any(|丗|{matches!(丗,L::乎{..}|L::仗{..}|L::亡{..})});let 仞=僨&&!兖&&l.乜()>=僩&&l.下(七)>=僧;if!仞{丸.乔=true;丸.三=三;return
丸;}乔.end();}let 从=丠;let 丠=乳.filter(|乳|!乳.free).map_or(丠,|乳|冐(丠,乳.产));let 丩=|产:乿|match(丠.乫,丠.举){(Some(乫),Some(举))=>Some(乫+(举-乫).mul_f64(产)),_=>None,};let
mut 久=伛{七,亍:false,limit:乨{乫:丩(僖),..丠},介:0,伪:众::default(),件:None,侣:傳(l),乣,伥:(0,0),};let mut 东=K::new();let mut 丬:K<仛> =K::new();let mut 佌=K::new();let mut
侉=false;let mut 亰:K<丰> =K::new();let mut 乌=久.乣.as_ref().filter(|g|g.start).map(|g|丰::亸(g.丙.clone()));while 丸.俙<僻&&(丬.is_empty()||!久.亵()){let 俿=match 乌.take(){Some(亂)=>久.亰(l,&亂,&东),None=>None,};let
丙=if let Some(丙)=俿{丙}else if 侉{let Some(亂)=亰.pop()else{break;};match 久.亰(l,&亂,&东){Some(丙)=>丙,None=>continue,}}else{久.侄(l,&东,&佌,true)};丸.俙+=1;let 傣=丬.iter().any(|p|p.三==丙.三);let
些=丙.first;let 傰=久.亵();let mut 丙=丙;let mut 傇=false;if!傰&&!傣{let 乢=偾(&丬,&丙.end).unwrap_or_else(||久.偆(&丙.end));傇=冹(&乢,&mut 东);丙.丘=Some(乢);}if!傣{丬.push(丙);}if
傰{break;}if!傇&&!侉{match 些{Some(些)=>佌.push(些),None=>{侉=true;亰=久.件.clone().unwrap_or_default();亰.retain(|a|!佌.contains(&乪(a.三())));let 亐=久.亐(l,l);if let(Some(亐),Some(k))=(&亐,係){亐.filter(l,k,&mut
亰);}let 乛=|a:&丰|{久.伪.get(&乪(a.三())).copied().unwrap_or(F::MIN)};match 亐.as_ref().filter(|_|促){Some(亐)=>{亰.sort_by_key(|a|(乛(a),亐.伳(l,a)));}None=>亰.sort_by_key(乛),}}}}}let
共=!久.亵();丸.亰=C::from(侉);丸.介=久.介;丸.东=东.len();丸.丬=丬.len();let 仮=||丠.举.is_some_and(|t|乮::now()>=t);let mut 予:K<P<F>> =vec![None;丬.len()];for 丐 in(0..丬.len()).rev(){if
丐+1<丬.len()&&仮(){break;}予[丐]=Some(久.佗(&丬[丐],&东));}let 伐=|予:&[P<F>]|{let mut 丑:P<(F,C)> =None;for(丐,丨)in 予.iter().enumerate().rev(){if let Some(丨)=*丨{if
丑.is_none_or(|(亨,_)|丨>亨){丑=Some((丨,丐));}}}丑};let mut 丑=伐(&予);久.limit.乫=丠.举;while let Some((_,丐))=丑{if!允||丬[丐].丘.is_some()||仮(){break;}let 乢=偾(&丬,&丬[丐].end).unwrap_or_else(||久.偆(&丬[丐].end));丬[丐].丘=Some(乢);丸.偖+=1;予[丐]=Some(久.佗(&丬[丐],&东));丑=伐(&予);}if
let Some(乳)=乳.filter(|乳|!乳.free||共){let 乽=丑.map(|(_,丐)|丐);let 俗=久.冑(&丬,&予,&东,(乽,乳),(从,乔));if let Some(丐)=俗{丑=Some((予[丐].unwrap_or(F::MIN),丐));}}else if
let Some(争)=乡{let 俿=乮::now();for(丐,丨)in 予.iter_mut().enumerate(){丨.get_or_insert_with(||久.佗(&丬[丐],&东));}丑=伐(&予);let 乽=丑.map(|(_,丐)|丐);let 俛=久.入(&丬,&予,&东,(乽,争),丠,乔);if
let Some(丐)=俛{丑=Some((予[丐].unwrap_or(F::MIN),丐));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",l.乜(),久.伥.0,久.伥.1,I::from(俛.is_some()&&俛!=乽),俿.elapsed().as_secs_f64()*1000.0);}丸.丨=丑.map(|(丨,_)|丨);if
let Some((_,丐))=丑{丸.傱=久.乣.as_ref().is_some_and(|g|!g.丙.is_empty()&&丬[丐].三.starts_with(&g.丙));丸.仳=久.乣.as_ref().map_or(0,|g|{g.仳.iter().filter(|p|p.iter().all(|c|丬[丐].三.contains(c))).count()});let
mut 专=l.clone();for&丗 in&丬[丐].三{if 专.乖(丗){丸.三.push(丗);}}}丸}fn 冯(丠:&dyn Fn(乮,O)->乨,mut 乔:五,俨:impl BufRead,侘:impl Write,)->Result<(),九>{let mut 仔=佅::default();临(俨,侘,|伫,亶,丕,乌|match
J::read(伫,亶,仇::侰,丕){Ok(l)=>{let 亥=乣(&l,&mut 仔);let 丸=match 亥{Some(乣)=>{傺(&l,丠(乌,丕),&mut 乔,Some(乣))}None=>倄(&l,丠(乌,丕),&mut 乔),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丕,丸.俙,丸.介,丸.东,丸.偖,丸.亰,I::from(丸.傱),丸.仳,乌.elapsed());克(&丸.三)}Err(伄)=>{eprintln!("plan: cannot read the input: {}"
,伄);"WAIT".to_string()}},)}const 儉:P<F> =None;const 兀:M=false;#[derive(Clone,Copy,PartialEq)]enum 佄{侲,亩,}#[derive(Clone,Copy)]struct 仚{丁:C,kind:佄,伉:M,value:F,}fn
了(l:&J,丂:C)->K<仚>{冡(l,丂,兀)}fn 冡(l:&J,丂:C,凓:M)->K<仚>{let(丼,丶)=侎(l);let(乁,丛)=(l.丄(丂),l.丄(1-丂));let(佔,伂)=(乀(l,乁),乀(l,丛));let 位=佞(l,&佔,&佔,&伂);let mut 万=K::new();for
丁 in(丼|丶).iter(){let 俜=乀(l,G::丁(丁));let 伉=乁.test(丁);let 丫=if 凓{佞(l,&佔,&俜,&伂)-佞(l,&伂,&俜,&佔)}else if 伉{let 僊=乀(l,兽(乁,丂,丁));位-佞(l,&僊,&僊,&伂)}else{佞(l,&佔,&俜,&伂)-位};万.push(仚{丁,kind:if
丶.test(丁){佄::侲}else{佄::亩},伉,value:丫,});}万.sort_by_key(|o|(-o.value,o.kind!=佄::侲,o.丁));万}fn 佞(l:&J,a:&[I;Q],g:&[I;Q],b:&[I;Q])->F{let mut n=0;for c in l.map().valid.iter(){let
d=a[c].min(g[c]);if d!=I::MAX&&d<b[c]{n+=1;}}n}fn 亭(了:&[仚])->K<仚>{了.iter().filter(|o|o.value>=儉.unwrap_or(1)).copied().collect()}fn 兽(丄:G,丂:C,丁:C)->G{let
乲=丄.世(G::丁(丁));let mut 乕=G::丁(U[丂])&乲;loop{let 丆=乕|(乕.丏()&乲);if 丆==乕{return 乕;}乕=丆;}}const 债:F=10;const 儇:F=100;#[derive(Clone,Copy)]enum 併{佊(O),乎(C),}#[derive(Clone,Copy)]struct
亠{临:O,俦:併,}#[derive(Clone,Copy)]struct 但{丁:C,ours:P<亠>,侗:P<亠>,theirs:P<亠>,亲:F,}fn 况(l:&J,丂:C,了:&[仚])->K<但>{let mut 万=K::new();for 乂 in 了.iter().filter(|o|!o.伉){let
丁=乂.丁;let(冩,侗)=假(l,丂,丁);let 並=丑(冩,侗);let(凘,凗)=假(l,1-丂,丁);let 丛=丑(凘,凗);let 临=|a:P<亠>|a.map_or(儇,|a|F::from(a.临));万.push(但{丁,ours:並,侗,theirs:丛,亲:临(丛)-临(並),});}万}fn
丑(代:P<亠>,佩:P<亠>)->P<亠>{match(代,佩){(Some(u),Some(t))=>Some(if t.临<u.临{t}else{u}),(u,t)=>u.or(t),}}fn 假(l:&J,乆:C,丁:C)->(P<亠>,P<亠>){let 丯=l.map();let mut
代:P<亠> =None;for 上 in l.丈(乆).iter(){let d=丯.业(上,丁);let Some(丌)=l.亟(上)else{continue;};if d!=I::MAX&&代.is_none_or(|u|O::from(d)<u.临){代=Some(亠{临:O::from(d),俦:併::佊(丌),});}}let
下=l.下(乆)+if 乆==l.両(){0}else{l.丢(乆)};let 侪=match(下,l.丢(乆)){(下,_)if 下>=债=>Some(0),(_,丢)if 丢<=0=>None,(下,丢)=>Some((债-下+丢-1)/丢),};let mut 佩:P<亠> =None;if let
Some(侪)=侪{let 云=l.丄(乆).丏()&丯.valid&l.义(乆,1);for 上 in 云.iter(){let d=丯.业(上,丁);if d!=I::MAX&&佩.is_none_or(|t|1+侪 as O+O::from(d)<t.临){佩=Some(亠{临:1+侪 as O+O::from(d),俦:併::乎(上),});}}}(代,佩)}const
倻:F=10;#[derive(Default)]struct 佅{傌:BTreeMap<O,C>,}#[derive(Default)]struct 仩{伆:K<(O,C)>,仆:K<(C,C)>,back:K<O>,}fn 伡(l:&J,丂:C,了:&[仚],伒:&[但],东:&mut 佅,)->仩{偈(l,丂,了,伒,东,l.丈(丂))}fn
偈(l:&J,丂:C,了:&[仚],伒:&[但],东:&mut 佅,俞:G,)->仩{let 丯=l.map();let 丈:BTreeMap<O,C> =(l.丈(丂)&俞).iter().filter_map(|c|l.亟(c).map(|丌|(丌,c))).collect();let mut 个:K<(仚,但)>
=K::new();for o in 亭(了).into_iter().filter(|o|!o.伉){if let Some(r)=伒.iter().find(|r|r.丁==o.丁){if r.ours.is_some()&&r.亲>=0{个.push((o,*r));}}}个.sort_by_key(|(o,r)|{(-o.value,o.kind!=佄::侲,r.ours.map_or(O::MAX,|a|a.临),o.丁,)});let
乒=|代:O,丟:C|O::from(丯.业(丈[&代],丟));let 偺=|亼:&BTreeMap<C,O>,佢:&BTreeSet<O>,丌:O|{佢.contains(&丌)||亼.values().any(|&u|u==丌)};let mut 亼:BTreeMap<C,O> =BTreeMap::new();for(&丌,&丟)in&东.傌{if
丈.contains_key(&丌)&&个.iter().any(|(o,_)|o.丁==丟)&&!亼.contains_key(&丟){亼.insert(丟,丌);}}let mut 佢:BTreeSet<O> =BTreeSet::new();for(o,_)in&个{let Some(&偼)=亼.get(&o.丁)else{continue;};let
俱=丈.keys().copied().filter(|&丌|!偺(&亼,&佢,丌)).map(|丌|(乒(丌,o.丁),丌)).filter(|&(d,_)|d!=O::from(I::MAX)).min();if let Some((d,丌))=俱{if d<乒(偼,o.丁){佢.insert(偼);亼.insert(o.丁,丌);}}}let
mut 仆=K::new();for(o,r)in&个{if 亼.contains_key(&o.丁){continue;}let 丮=丈.keys().copied().filter(|&丌|!偺(&亼,&佢,丌)).map(|丌|(乒(丌,o.丁),丌)).filter(|&(d,_)|d!=O::from(I::MAX)).min();let
僁=丮.map(|(d,_)|F::from(d));let 侧=r.侗.and_then(|t|match t.俦{併::乎(丁)if l.下(丂)-倻*仆.len()as F>=倻&&!仆.iter().any(|&(c,_)|c==丁)=>{Some((丁,F::from(t.临)))}_=>None,});let
傽=侧.map(|(_,t)|t);let 僂=match(僁,傽){(Some(u),Some(t))=>t<u,(None,Some(_))=>true,_=>false,};let 俗=if 僂{傽}else{僁};let Some(临)=俗 else{continue;};if r.theirs.map_or(100,|a|F::from(a.临))<临{continue;}match(僂,侧,丮){(true,Some((丁,_)),_)=>仆.push((丁,o.丁)),(false,_,Some((_,丌)))=>{亼.insert(o.丁,丌);}_=>{}}}let
mut 万=仩{仆,..仩::default()};for(o,_)in&个{if let Some(&丌)=亼.get(&o.丁){万.伆.push((丌,o.丁));}}万.back=l.丈(丂).iter().filter_map(|c|l.亟(c)).filter(|丌|!万.伆.iter().any(|&(u,_)|u==*丌)).collect();万.back.sort_unstable();东.傌=万.伆.iter().copied().collect();万}const
值:F=10;fn 偔(l:&J,丂:C,丌:O)->P<C>{l.丈(丂).iter().find(|&c|l.亟(c)==Some(丌))}fn 傯(l:&J,丂:C,上:C,丟:C)->K<C>{let 丯=l.map();let 亱=丯.业(上,丟);if 亱==I::MAX||亱==0{return
K::new();}let mut 万:K<C> =(G::丁(上).丏()&丯.valid).iter().filter(|&n|丯.业(n,丟)<亱).collect();万.sort_by_key(|&n|(l.丒(丂).test(n),n));万}fn 今(专:&mut J,万:&mut Vec<L>,丗:L)->M{let
傎=专.乖(丗);if 傎{万.push(丗);}傎}#[derive(Clone,Copy)]struct 会{俸:M,guard:I,偩:M,傢:M,}fn 仳(l:&J,仔:&仩,亗:会)->K<K<L>>{let mut 万=K::new();for&(丌,丟)in&仔.伆{let 冦=仩{伆:vec![(丌,丟)],..仩::default()};let
侚=傲(l,&冦,会{俸:false,..亗},);if!侚.is_empty(){万.push(侚);}}万}fn 丞(专:&J,丌:O,上:C,丣:C,仌:M,亗:会,)->P<K<L>>{let 丂=专.両();let mut 乃=专.clone();let mut 三=K::new();let(x,y)=乭(丣);if!今(&mut
乃,&mut 三,L::互{丌,x,y}){return None;}if 仌&&亗.guard!=0{let(伇,伈)=乭(上);let 仏=if 亗.guard==1{L::亡{x:伇,y:伈}}else{L::乎{丅:1,x:伇,y:伈,}};if!今(&mut 乃,&mut 三,仏){return
None;}}if 亗.傢&&佦(&乃,丂)>佦(专,丂){return None;}Some(三)}fn 傲(l:&J,仔:&仩,亗:会)->K<L>{let 丂=l.両();let 丯=l.map();let mut 专=l.clone();let mut 万=K::new();let 串=串(l,1-丂);let
mut 乱:K<(O,C)> =K::new();for&(丌,丟)in&仔.伆{let Some(上)=偔(&专,丂,丌)else{continue;};if!专.事().test(上){continue;}let 仌=串.test(上);for 丣 in 傯(&专,丂,上,丟){if let Some(三)=丞(&专,丌,上,丣,仌,亗){for
丗 in&三{专.乖(*丗);}if 仌&&亗.guard==0{乱.push((丌,上));}万.extend(三);break;}}}for&(丌,丟)in&仔.伆{if 专.下(丂)<值{break;}let Some(丩)=偔(&专,丂,丌)else{continue;};let 児=乱.iter().find(|&&(u,_)|u==丌).map(|&(_,c)|c);let
且=match 児{Some(丁)if 亗.偩=>vec![丁],_=>傯(&专,丂,丩,丟),};for 丣 in 且{let(x,y)=乭(丣);if 今(&mut 专,&mut 万,L::乎{丅:1,x,y}){break;}}}if 亗.俸{for&(_,丟)in&仔.仆{if 专.下(丂)<值{break;}let
云=专.丄(丂).丏()&丯.valid;let mut 且:K<C> =云.iter().filter(|&c|丯.业(c,丟)!=I::MAX).collect();且.sort_by_key(|&c|(丯.业(c,丟),c));for 丣 in 且{let(x,y)=乭(丣);if 今(&mut
专,&mut 万,L::乎{丅:1,x,y}){break;}}}}万}const 倽:I=0;const 儷:I=1;const 倫:F=0;const 儊:M=false;const 僦:I=0;const 僜:M=false;const 儝:M=false;const 僎:M=false;const
僢:O=7;const 儺:O=14;const 儤:M=倽!=0||倫!=0;struct 份{丙:K<L>,傍:M,start:M,仳:K<K<L>>,了:K<(C,F,F)>,伴:F,}impl 份{fn 侥(&self,l:&J,丂:C)->F{if self.伴==0{return 0;}let(乁,丛)=(l.丄(丂),l.丄(1-丂));let
mut 乶=0;for&(丁,丫,什)in&self.了{乶+=if 乁.test(丁){丫}else if 丛.test(丁){-丫}else{什};}self.伴*乶/4}}fn 乣(l:&J,东:&mut 佅)->P<份>{let 二=l.乜();if!儤||!(僢..=儺).contains(&二)||l.两().is_some(){return
None;}冄(l,东,償)}#[derive(Clone,Copy)]struct 佼{仯:I,亗:会,俌:M,伴:F,俵:M,}const 償:佼=佼{仯:倽,亗:会{俸:儷==2,guard:僦,偩:僜,傢:儝,},俌:僎,伴:倫,俵:儊,};fn 冄(l:&J,东:&mut 佅,之:佼)->P<份>{let
佼{仯,亗,俌,伴,俵,}=之;let 丂=l.両();let 了=了(l,丂);let 伒=况(l,丂,&了);let 仔=if 俌{let 俞=l.丈(丂).世(串(l,1-丂));偈(l,丂,&了,&伒,东,俞)}else{伡(l,丂,&了,&伒,东)};let 丙=if 仯!=0{傲(l,&仔,亗)}else{K::new()};let
亭=亭(&了);let 凖=亭.iter().map(|o|{let 亲=伒.iter().find(|r|r.丁==o.丁).map_or(0,|r|r.亲.clamp(-1,1));let 什=if 俵{o.value*亲}else{0};(o.丁,o.value,什)}).collect();let
冫=if 仯&4!=0{仳(l,&仔,亗)}else{K::new()};Some(份{仳:冫,傍:!丙.is_empty()&&仯&1!=0,start:!丙.is_empty()&&仯&2!=0,丙,了:凖,伴,})}const 儲:&str="׳椮浦粜顯漏煵波螲〴ꁜ却⬖ﾊ瀄颡뷻쓓퟊㧉鵃ꨠ渠诡懕豐퀊틞ⴂ⦃맷꽩灹칁쿜埓㞄뾢ῂए蕰穱茄⻯逎黷䒌䝷㐺亮φ䨋ᢞꦏ㠬Տᜅ᷊Ⴒ꺬뱌蔆悸ቝ蘱ꅺ쏉묇踗榴뾵碴ꀊ˯᮴莈繄探ꉷ襩鋊㍄탊赍䮟ᳺ囔ᬡ狮죇ꥻ镵葛⤈齢⸫ءؚ矹쭐쨒걕钣有㔑畳짉谶漰᷄纼뜺剷Ĩ翾쳉鍞ꋤ`柫볘뇣駟氯襟弸僸洂౓먨৛罆쯙㒫銷驯Ღ꽖據䋉ྏ护뷨䌞鎡篻ꦆ轛ડ蹮ኌ팱眄얜ƻ㖪ࣩ樖讞魞컙旻ꯚ찧鳄㯹ť캹剪詨댯画帙᪒爠盭늓ਲ켃ࢪ琳ೡ懊吾᭹睆줾䡋獙㴉봂➜삜푎郆થ괬⿬ṓ悊ឩ堤湹潰੬뻹틫⭸耣ધᔉﴱ垭䯁걙ꊒ边氤Ƭử㵒觷쉴䏉宎患䭟숾嗏橣Ⱃ鼼廚鮒鍶ⷭ求㻅穻빃咤㸱皪䑲ﾃ穔︓컝됶㜰ぅ妼梩鮯ਚ梣닏謏척漥⇽阔ﬞ廧䋐旟昛ಉ⬉㤀픲㒒薑间砰闈䛌Ĳ올媯ᩩ泈朡㕵饚ו䜛熋谷➭쌳떾쉻暻䒭ꅵࣳ᡺顗䎞᳃习뺰⡻樸❲笞ẟ㩴⛐䱿뽆喞ﰘ袃涸泮Ḇ㕴គ＂₶㑮툀혣힓ᤀ繨ᑧ벳娘ⲧ렎⃽䦖˺ಆ殜涝齫ף茒ꚙ䙫ꤖ諓此≕봤∲㣾㹥팤ྟ펀ᜱ荬犅䊠鲎셎㯢똺㣫쵵ⷍ绕뙁ඍ㾞톴骨Ӛ널㞼쫄貶㐍ᘇ㼮퓌㨚婠䦇⩣ǜ႑譇瘺䟖煦䠷۠ђⲤꬣ镯挎䒎좿ᙼ㷹꣊⮐槢뉷ຣ힥䶏ꄈ睍Ꮷሮ䎽㩭굗彦橞䆨❡ᡵ澭䭼ꦅ宒鐸옖回雸岟礔錯Ż⺾⢸꾻䪖턉᧟떞醌ꓘ힓ⴔᒒ鞙睼쥟ꐼࣾ쾄Āħ؁몱▏ꄧ䑎㳨獼뷮ꎀ찿ﰈ厓਌珜ⲵ啫뻫灕湘ⲓ㜓曩ẋ燛絣瑭㣽鳮〮羌鏥∶˞琓੆걄⋰㲉ᮩ햀涣瑏渐骩᳦谊뽬⾅浇થ⴨Ą釔틯ꁶ캫㐜㇓Ό灕妚ꎆꁦ袈粹旯䆿鎮矛뙰첦䫳ꆍ薿馻Ⴤ徚ꁍ窳ꮌ轞ɕ⠸ꗤ䷸ꇈ밙ꌭᚈ꿑헦碗୞쟨ₛ㣚援篴⃢㞠⿐崜쨼△쮿♌ઇ填ċ깵莑퉜娴凌쉉ᡆ紐惲Ꮷ⛆筄䆓ﺳ磐菀ऀ簉ܝ豻꧿쀇瓢ᙄ╸禗䊅ࠣ싈벑㪒ﺜ쾵흛岂ͰⷫԊ㚘扙嗝⦦蹰뎄ꖤꃱɖ泡誳冡韬嶁礀㙐ﾷ졗ꤟퟚĊ⨈쑭៽廆喆旮燔ⲳί枖㪸캔啟㔶ⲉಧ밋쿌펍搒캋洋轺膹궯⛏턥褈俚㺱┷݋䠧꘢旾쎜鼾팅뒎䫦怫풴씰杼眸礤ᥐ뗌꛶͞뿸㋚孃衫ｭĲ鼀䳖䩎캢ꊩ耭堠裶᠖榉灾뿼楎ⶦ⟭௯쵍悊邷鮤⊝炭卺ີ噕뷯뛧뷴뇔ᆼ艆줠䞓푱嚛䱴禿⼮燨天䡘ꀀ뉙슯왦哎꘏✚寷枘圫꿇┫籍㒆Ĕ妰㤻뵝霂Ṻ뇔숌ų颃ᦣ돶꘣ᗲ㨰쎕䕉ⓥ⩕霂ᦕꊡ齾Ꮆ઄ɺ觢쮉缯因蒾㩳㵟䲤悵쒀⏥ओ泀ⶲ돦瘩葑點獇蕑걱嚆뇌찿땀滐鼁ӀƢૹᡂ⫈稍理䍆狑힊쩳䗁쒏焿ⷐඉ혖㕟ﲌ枠极養䝕믩臘熎籩齚눳氁ꞩ링쟽珨㝐ף湑ꆜĒ뎃덟该覕呋竹囎ꕎ㈕倭毒嚁䏠ﴹ鑺퀘᳟䟓渺䪁懩Ċ侂췴펡誂萪ⶅڷ贇枠ﾔ帺阷勯銫릅붸ᝢɳ䎛腓ƃ⇉혵倚鉄龚┨曞肛ᬊ洏횷䀷璟뺽픻躔탡騂諯㎂犍ឩ륃㚃낉皕엽멽呐嶦딏掠伎罹芸˦ᙎ咙ぱ䟹ਈ苕迫ⲷ爭ﭽ뙿롏ﱽ᜽ⵉ晚ޤ偤艹꼈숹⵾൓ྠഡ杁㩰㩓ꀘ얝愋⓮휦炘Თ㕑溞Ʋ埓骣㬋࡚༙ꡯ彵곘ఔ၎誌뤻鰩톂ꦢŦ螠哠喐붗趓鎚贰ᚒ꠿扣桃䔿׋쌢뜢녢떯⾤乞ꓺ廙橬視秳亠㶲金띅绒ᑊѰ푿鹮牱䶠⥌Ɵ뫲塰瞽ප譓곽龄㈚ꍈ洱ꠊ嵂妩擿㕊钺摠霦᥅Ċ揗荁㑕ὒ婧勉뇁⤡퀁὘絥闅譡ቜᒴ耊隘顑솞溣䈧喐鐡具怉ㆍ䄻↉氍᳕巏㿀锵⾺畝ﺓ㌘ﻀ䀧政塱鵭뱲瓬퉩꫄庙གᄃᅃ挂饼ᤵ䜦㾎힂ᵠ໛Ĕ俦孇囬酵赋ᦳ줰⠴ꯐ錂祜歍᭍튓혀뚠⑋乷ᵱ圤屌媇ꇯ頊䳞♝耥朁❨じఘ⬮ʑ᎕ꬦ交ಚῧ鑾氭䯷鿭퀤념蕿䧾긏嬗ᢜ獚ሏ摒休ᑫĞ睒ⶲ䉮䁬䗹ᥒ셐ᅉ㨓驽ﻊ鯞砉铏埱ꟃ㥋钳돮㰪҃ໞ흿運㈩⥴鑸嬴拽㒽髀麶⢄왬䄫孻㫷ഀ蚵揟邏ᣋఅ訤樌遹袎询榙걒啄퀚㧰襄⹟ɮڦ嵍슾ȹݰ晣毁Ŗ貱跭ᤁ臝㚋術紧득㥽੾軌๩빽깜ᤈ竾䑻橣౗帉欞팵趽삸歳灙ㇵ䞜磖長熱츊鹫઱↞懇䪥◺䒗㳆ꀫ㸢뫩⸶똤粦ࢉ進뛘裡힭Ǟ껝걒箁줊뉽恹陊丬患㠇痖⇊탔誉욯⹨밙뵡勘Ƕ㏝쬥씪爍ﱮ뮫䔎ꩢ抾묡薡涅氂䅄栙⫊㵮蜾㠃牙埯ꢤ⁆띏伴館犽혌꒕㰠봽栺횊觽숐䗭뿝縅䄑Ċ鏆䢮᛿凚懅ᔆ㺮捆嶴༂쌎䉕ʹᓛ勅ᵝἙ噰䖛셷ᜅ㺐汸番⩜⚘젎叉䗹腓ꞇ퇝늿軽ꭢ궰➋헢⤳戸햖峛鼫乑ㄜ妐韍纏ﲪ涊世뒼Ọ靭顭ྍ㚨탩ㇵ돇ƃ늭ㅝ稷Ⱝ┹獚経쥩ꀥ헟鈚ᶪ푬ᡦ䡨㊕㼤೺鲞ꢵ뙈Ἃ熿첁⪌ޢ杢魖兂짼迊欔ﻩ蟢洴䞈簔皽槧彲澣擝镧欭뽅鼄䕈뜷᷺洇ﳱ愘䂛볕ሦ㿷蟶鹓䰽Ĕ묳眷Ř䫦䁈㹼Ⓑ牉梩娮ↄ뒊囶⇷꽶뫉韭睥읷썊謣澻쳩ச㤂늢ǀ裯巴돏胫囎돰캎㉥氫籬ꡲ澑唙蓮뼏얳ꮞԾ➍뭞귭襗⨁⽜亼黮睾锗ꘗᗝ憎䚃䙕㤶Ğ硛Ұᴋ됲쥫矵鸬䫂糮骶⻬䡣ᢧ驄ꨝ䴊ࠒ爋ᜎ侢悴辧添घ惙査턪칿圐筢ऴ㤟䔬륿ꛀ婾銷诰렡奥睛폏宣鏰맭ꬠ渽欈ㆴ帞ባϷ寰郷䄯픞牭ᙑ붨أ딩擾夡噻㢷뱜漍緫㴪⌡並䈷덆ꑥ苂獳춆ힽ≞适딉咛挘鶳뵨﬈゜ᕯ㯮넰⼗৅䷱Ꮒ稰裴키賬栬옧ǥ外䓴㸂ꆐ毭ﲺ磐⪶몞ㇾᰊꉘ஍釋礻ର還境ĩ坵ᵬഅ▋绳篓ꃱퟆߟퟳ넹駕챭騛규嫤ㅮ듨뢠剽媡㞃넍뱅䧛㙟洄޸㗴᜵헭귎㸀폂蝜⇧减뭙빻뢐꒽쀦厅뛑쬑鲌푇㖅࢐㈼듨흍릷⵴졺劆Ĩ製ජൽ陾킛娭ﾸꁎ玮뜌癙缃童໘输溵⋴Ⴌ갟ﱖ㯇烘飨枬⌿᚟䀅䒡蚽䂶㲂高₾㹧瀣ࣧ荋䐩둙觅鹛鸭霒㺍땭齍៓孔뎥ˉ긡ꊁ䷌ꨮ擋䥁ǞퟘĽ쵞捶䳁墨Ď矠૏䑣᠕畋鬋槻䳔紮秠鬆閊ᯋ䣿ꝟ散雟鑀㪚琱⚰鍌⢲楋謯屡䩙됟ᢊၠ躴嫛鏆삟★୑罭⤍˙ꗩ巔ץꛘ忶ꪧ騅⺠㆛ᘧ∐凋Ğ睒蘀呗㭚ꑍ飡渋눾둈坛㔨褸ⴙ轖긺赲봇킏⮀⠡極舓鐃⺗⣺蹱欮팁쎀꣘뚟尊䖈⯀౉哬컐贆䎖톏࿽澈财⬾羊㪷钼蜝繼↰꒨ꪨ尘┎較懻㱎Ğ뇚ⷄ栈쯖冬鋰蔈橵♙䟧ƀ煄뵏ﻊ䎑㪞숾鸥垸ㅃ㙭᷽ﲭ늑谂ꖎ鈌㭷ᗬ蕻훢털ꉼ쪕㍂줾왐瑍篇笍厙〧⮀䳋༞픨悙ꎙ㳒큠䴞厤뭒㓤콭붴߂躺爬␨酫ⓟ䒘꧘錋흇垸輻퇙筂鰞ᶿ⎍味豜Ⲫ궤᭓黫ྂၝ༷鮅ⱹ懞奈䏪衶惤⩤␍㣪쀇쩔湃攄崣ꊮ䙊麏䝠携ꦋ蕋䆳鯒憾譆襚잯땧룗䰵Ċ侚騳⯰謝ॼ駕ꮦ폽儽䓢퇟Ἢ疖평늞躶廈㇅㾽㥭⏦൥楝짊峝껅꿙飃ꩣ⪨랆澰⍞骐䮓믔척띎ᙎ稢؇ഃ촥㔄ﳰ䧇格➰ບ撩༱͕Ῥമ劘㷲パ囫᭖▾㱦ෑ튛馎㑢종︰韙퀏㌢븣䇾聆襆觀뚓짖㪳釤ꦱჱ稙䍣黇錓䜡橂럽讁碲ʮ㏷좌ꃟ첓崶燝쳅ꭣ꟦㻧収햁ꧦ됚鄇咷૘ʁ鲹ो鐍周慧灢簍㱣餡쾚⚫갲銖̍媞ⴹ뫴㫤뀡絠්則ᘼ峈䪨쇁ᔨ줮紶띎著餢朚ዽ띚삫샲雥纭䨋涫䄵ᅼ뽌吋㝍袭ꄳᘷ⸟嶿䓏⒢ꕤꇘ쬽栛祯Ĩ齝綱鸕엁昪勅폦娳톣竰誾ꊫ걨왱쁎픾ꇆ톀秹௔䛲Ϗ澧姝᤼僳椐帀ീ蝛൯㝗✨㑼卟涍쑞杴싹㡶톿杈翽ƴп㟆ꖿ튤밻墔䍵♘ꟺ㊘玳觏ﺫ쥂湔亼Ƥꇐᇚ驳씜ﭞ曝ഩ嬳薚ﻓ樇犎앐廽᪛⑌簪띶嶡渄ḯ⬗錹샤풜⿸㚂묒䳄ⲗ䌅㊦黩儅ॼ掻ℝ蜑㽒Б혆ܷ蓩᫕碭⾾≡䶘ᖴ첊ҷ䞌몞妼휆ꕲű㉣뼋汞苛Ĕ俩穨贞옟佩ꌁ쳍鰿㲴럖賶ᖲ쬁壇ꦧ숍鴲┇鎷⌼뉫囆︃졈㋈ⲷ唬ꘇ鋾䫗ꢛ㺇疯⡇梖澷稅욟㉳৵織뛖ホꖾ骎䲺蘭灖斏목⫌ऍ앩昁Ƙ觙畻΋雿᫗ꔃ嶐⒥￧襱摒쭳䝞뼝瘙ᘅᰠ﨧蝜큌蠏緶⤬봭䐡䱃෥삫뎖햄븴㧇迡忪뉺앬⚰煃ഐᷝ휰膦뀭厌珈ߧ켃Ώ᧯ᾐ븻ğ畆蛜ณ༳宫ᆒ鳟粜⟔ご蜵ⴏ̨鰊姷挊荰囆廋ㆁ퇼﹍ᓭ쭷泎潯都⿌忨욎儉쓓᝖泳盘봧瓟帔嘟⹲╷뿤䌶顝餃藉㼸깤⸅⇣䦜Ⰳ땒ӕ惚磖฽ސ៝䆰넣施땉尋欯弛䵅懠垩쨫鴂㱒ᦥ誜䏆緭磫㤆ᩭ䕈羡粿虓麬뗅ꓰ㧺ർ彌৚ꄊ啛γ兞붘碒̗녡칪퀚竡닖゚齛౓ꦉ솊坻᜙遍㼣銂◉ἝĲ올嫔쯫䶏އ醩俄ₔ녰骨䀑鼠퀲뜸⽵㋦쌽泄䁷걀慡鉌列讂쒏ᏹ䄲驼憷철﮵⺢硖ꖁ됊笥廚쪹씡拵諶澈楋庯襾玏硢ꨥ׶쵏딝훨涝Ỳ㮨挼瀌뛓全縘Ĕ兾헆굊⢴籁Ͱ筣瓢笗꼎呣➤橦훣ᇗ噫닣䄤楢뱻ⱘ휕헙魻䯗璿㔆颙ᓢ䱳⯗쉒籥᾽텨끆얄䱪혰㬴ꗨ⋉崒컂໾汨鞟㬤챑䨉读䈻輂ᵝ몏˛뎔膤꿓ᒷ죦㴑⩆墊儙鴐몎滵ꯃ㹈茏찙终褋僵◓隅鼿뢚䰼攒쭙옳騤趤⊯ኲ哣꾐嬺樀ᔖ뎧魯꠶䒽耫簒㿂洁㹴䥢酄﫳啭騽爝隯큮ࢦ⡠Ċ넍ធ樳릕术綢︩ザ뚋ꋥ猺谙말ഐ漫ᇰⱓﯙ芛晰赢Ą熡Ⱳப▝ｱ萨跕༰쭹휍趦ᇩ䲇㬎핗ｯ뿎鵋껢쵹ᵍ뎸襮㬠尨뺅ﵪ톼र액䒇燜ퟕ鈘쑳ăᚽ잽冋爿ᆟ蠔申眆뤏㝏삽◙諺殳傗噊鵃뎆ೋፓ묦뼃虧홠剱ƌ餳깒ࡡ鷀Ǉ↹몗鯴グ૽⌜鍙㶔廾ᤨ਀菗㹤㲿孆龹⋁㢗碭㸻곢䩡賙࡯᝝”귅ῧ㣾竵罫孍땴⭜툾명⨧ﷸ郂ゆ㱔ũ昼㱥䘒甋꘿绻布曮鼀쎤뜍낒ᄿꉪ鼳ł鱟䄢ꀉ兕ꍻቺ仁耱⧤㱾훩㳮悆⍙瓼뺼꓁ᯘ᭪濾頺掜ㅬőĴ㬺쩢䍗ᒄ㬔娙䶗寜퇦רႭ䧓띾䠈≳ⱕᥜ흍骕▥ἵ㜸䕹懠巾ᐔⶤ扊쬏௏ᜑஒ䌰눁⾞䢗彵훝塛װ怂鱍鋊鼦损ᖇ몛찥踁쪆틮䣿솆佁⼩뀍⌦Ġ栜錮쀅挣Ⰾꙛ秭竳蝓돈嬎ศⱈゝ맯뤂㤈‘㫔ᐖ畨㏐䡍拰ퟴ⢒䬗ದጸ浃ྫഁ弧䕡幘ꡐ㡡廴䉊ᷱ亱㻊艊᫶ܶ뼌췵ꂦ橴濭Ⱉ버㉅빗돟࿃嬨Ԝ赀⹫䰶뾘㮞菽伸ⵀᾷ祝㻧ｻ籼鿯쪩瘾ٹ秹嬳ᇼⶎ쎓ꋽꎕ㌩캿㈵㵂Ͻ胅￠嫤♲텶驫는꺗矷뫮橤ᎏ䂢椛䯾傿偽Ỿ嫄釟ᥲ甩謥땀₶痍葂♾쵈蛌편̀藣拫蹀톛召ⅶ㶏䜎䩥ೲߝ妚㓵渠Ḋ릓꜏౐뛲悴㽤ꗤꦝ퇨멐ꙇ홊揵ܴ跬㪝舓䃪⥰鸹廪细儀﹦朩䋙︊숞溤꽥뾂仉㫖㽮ᒀ룏뒉毀額ㅩ☓햋ฤĪ咮댆䊗⩁ꄶ쵪䋫㴺閜◆왫滳罣㼴ɤ竘髐檜갖⊃꒱ꆤႠ㪻皘슀팰難ầ㕌睉쏧㱍ჷ姶୯姀窷ຽ耭ᘽ⌠鑦쀢霪倁ၙ췞츃㞑㶠醯Ĩ䮼㵓⿍ޤ᳴ሗ槅︸攸ꏽ⫧庌᩿⧲怹竿䤂㓨䙲꛿抢郶봣执걇왴Ꝛ궸似끘釡膅䁨ሶ⫺韑ᖹ淼즪㯻兛隤灵츂퀝ᜂ턣相炁팤뚴扦囫Ĩꢊ喞饈瑸䗛뜂೩苮斣㪇ᐜ縒냣쿳啲撶㕭郾활ᘔ출懚戗볻駂걶輕٘ۛ旟ශ꫼癔ఀ彜겂雿㩲납臂ꇥ칤ᜥ㐹睕剭︊慈ކ듒蒦Ү쒝쒀⨕ꗉⓂ談኱꛿䵴Ė㚜ʹ紁䐶槞㕁쫄諿㉣孿ꆦ궗夙肬斔ﬄ辀ᢇ瑫Ⓢ徳稗辭嚃朠馽⮧匭ꬎힾ㑩⥈퓘瘺ፊ녧䪍쯂쪡쩸萼Ჯ抇㟻ᇭ᭢ྭ笕靹엃서⮮㓔텚袁⓲ᒒ졗Ĩ黁텚콰旓䙏姵੒䵖⢒桳톼릮蚂鑖䑥薴ၾ씖묚䔋ᱹງ竽럤ꀲ㕀‾놻⽨ݡ岗铏ܻ耽맍ⷬ쀐叹䶻侚腺㉍섛葠ࡽ蔘㗑㾵侅紹끺〺೑哔얬೜ᩀߵⰽ뢶㱺㎐掗滣ꥺϳ誐鎸ﯔ垅ᾳ呑ڹ㙑⎎要易鈜赵轍䦠瀫춓魵袖﹪쑟篎ꑪ㛦鄲䗩쒞䵧孴䖰ꀣ蒐蘺饒閤᭫ᚦᢢ⫝̸蟕昶睫耧胇畠Ĳ욄⬓칱郸䵱᷁ꔷ䁢⢐๔ﲶ슝秓嫌⼆彁끾⊌轂눂下不ͺ뒆蟠풂牝릹隡뚀芖混鍠酃䎐℟㛅✡ﲡᾘ⪍뇮物瑴源ਹ彠Ꞽу㰗❘뱶鑫槣Ƈ몢ꖩﲤ쎡㦩៩᭤䋖䃝荾罆죔镏ⴡ梜铓␔萵ꦊᦔ͎豊㇙銴㿿脮髞⑦銣羸部匽橥瑴垉䓢齦撎랚辶ￂօꏡṊ㥪ⶻ⟷扈ᥭ뾾얐澢〔㍅ၶꭴ翊ť俾皇硷ꖄ갽⻅튶ꁢ䁶襇涳獭灵턙榑璼兀䡃宀福ﴺි⡘➑ᐆ鉞숦妌쾡뢝舘☚ￎ콋菪䯤嫹⼮刋甆譶鄵ތ㍘⦞怿寕쬋迍筬쉽虯ꉭꬷꃲꝃ去ꯏĲ옭⧧녳禪ꉲ斉нݪꎍ膘睞㥉勴귥ŧ쟃⻱琙䶴ⵣ䀲庈貾Ꭼ닾眐蛯㣿붺镈昚꺰攀剢頻ሴ킛벼崝郋憜쀭ྟ侪㚌퉪탆ꪍ蟈猲塞诘戥韔Ĕ倕䬎ⳉ㑙ꎊ糃퀠콠逍ᰕ륝햫䆩㔚茩徇೘懈Ꮠ߾퓛떠ׯ읹膘谲ɳ㲼⢰屢в榵Ｃཏၐ籴爠务뽈掏㏳蜶妸杴뀻標霌੉࿁좬銕ҙ價傯濨䴺鮗畏䭋蠅Ἣ릷썾㞭麆켔ᮖ㖉ͳ᏿㹩葐枃좢迉䭃옙赥य귟鎮㘛ꞑꠌ怢ؤ⯔셃揽ḛ鸃ﶀᕥᛎץッቃ擆ള㶬攗륃峕㈕➥垧왚硐Ċ⯹蜭伢껷郣䒘殕욻ї⋻꾴٩챊탪茟╞⤽腍㻤궸픢쒚妕囇늱廪睡䖑벧ڮ耉❶븭጗狧믟淳ᏹ๳돸⳿ꋑ홫厾慝歇柔噻閆燭씑⤘媧͟ﭢ羀ɳ袄♑㬒짦꣇旇䥤袷琍첧験⭝ԇ瘛콝禢焧踏펖ｖה㑗㵑惼ዹΧ먹顱䏬⍶ᣵ机뒺蘝줙塱ᒘ祩쿀穟➻ꕕ鞜䠧ᑅ뷪뻢ㅈ葑䭱띹鵞ꨞ筚㶤Ĳ쥌䘛䝸䦠喝Ꞻ縓徕䫀긎㪅⻝䔳亱▇ꃣ嘊⿺肉祘垷ↀ嬀귲髎͓牏閾탯ゼ೒拉灪✶绐磨姇ꭘ쌺껥耾ꚲ퐀ɀ練骘優弞쾃副셡訧❸묣ߤ塖倝︉꽌쯭맧㯕埍㽴﮻욅ꓩ䟴⹞俞긮咉腀쓭帤뇈薈趍봢쓪䯯랤뉨할텔壳ꩆ褴얷຀렺㤳⚣떫칝靕㴦騪嵉ㄬ䨋秡꾦䯣咷溾ḹ䕩彿컆쾡謭⃦Ğ瞂ﻄᬼ쉲阺᝱ሒ玊뀙틶똹㋬軥ɀꪅὑ嘿巃の皰윥㕸⧊廠呎ޚ㣨ﾧ㼧횰ᴍ璒᪇싒묣㛹玓쀝朐렣䬜灯䕄虍俢⒇狞䔗ퟄ馄輁䶍⛧Ĩ鼛틜㭳㋹ⴓ횺椮Ⰹ吰ꈇ뱼拓ថ≀㫰齁ﾈៀᥪℍ괍躜䈬㊻놳蜾⧆洸銬処㫛鉿襉㨗탟仆웄꣱⠰䛆ﵱ櫰녟돧슗ᑃ盦ၑℭ餣︕ⶺኩ⠶秲䌯抛Ĳ뱡䞂꥛·ﵨㄯ껲ㆬ覵刱轇㞋叡ꦮ薯㳦ᴂ伂칹㽛ඃᠫꅝᜊ璤餏ﰴᘗ඾뼊꓇㻏冫䷣穃鈏醅உ옽츝ꖹ궼饓酳㻔ᨭ笂ঢ଎짻ᣏᡸﭕﬗ껄ꭲ႗Ğ睒鹙㞊ꛎ쁒ⴣ狖簄飛✀茜籋篇оⷈ಍ꥢ͜剎ᯑ䯨ￕ貃捒雴웯㾘ⴶ児팦쵳놰ꑬ鲻岩ꎮ䬔쯜衏긠迿굉䠮郲顇㖬釆㛇ᩁ䠳먍𢡄ⱘ蝧䒏ȑ旂칞㡓䏤쪟耤葸㾗ﻐ褐ظᗂ挱ቒ愁㡾ﲽ憎늂徯䖛Ὥ㓽탏伄ꭗ涡ⅉᾴ藚᜙羙਩・紻土ḿ䓷菻䔻뀴嫍㠞܀ꯛ㟨蘐炉宨ᴃⴙ柗䈿Ĩꄈ鳝筆ᨇ痀㯳솧삯붜ᥠ牀硑揬燭莄↨뢰雍兦콊镧哬ཀꡗ쇆券먢뼒伭麵燧〙矩匯鼪䶅፮⯮䒥뢘࿰껜僴㺘腧ゃ샜첎䓻贏嗟柩遜ﯮ⾎봾菔ĳ鱄髣凃ᄧ䙫㫓ꆪᙉ慭憕ꒊ貮鿨穀叜隫猺ᐪ悂㙸᫵尝햊㒏⛫뾱涫颉林吃⺃ⰱ㺇魓뫪料밂史斍뙴ɗ爾၆Ἳ鏫炖᝷槽㾷晄ෙৱ崙ᙾ죜얪Ĕ冥넰␭즕씺搱ў㍱赬䲣峐咶༿釃㣮璯硽䔦冫ꊐ⏼繵ܒ㹨뜧披潷퇀뗊胒섞秋餡㧜씮๚蜫피ⱷ唗㼽ꌝ癋푘尿쵧␋唚녭〚ㅜⲻᔯ좢蓙俰稦Ĩ麿䣟ꍟꞎꂚꖂ懲ꂯ㒓씘뎂ʬ᥸뮥䄝벚ޣݖ褏͜蔥㗒偻뜋熴ꄬ抦㳔ᗨӽꬥ猳杕홴曁烿蠹ल驝ᆭ鷚慊卆Խ扣漰㯃ꔦꤸ戜廑褵惵ꯒ⢛꧲䳞벝튓Ĕ俥⛔ᇞ褛脈服啀菇떢憍瑍㙷褆왹軬쭢殄尹ꌴ⟧쿿ꄉ塜̚蒒㬗⪚猌ᢔ몗̚ꀬ⩚츜ﰧ콱틛땭ᔑ侶䏖悪犋迓僘⧿䊣慱鹟콖랞ਏۆ䲼儦逤﩮홪荁Ĩ麿鶁耷䭲阕邳튑䦫㽆痠䨵蜴⫪ᢍ춿悎丕뤦榏㑼抩ຍ骦䵤ⴠ새啉䭍諝ﴪ폧蝒٧ෘ鱰꿊᩸㓡弜㬿驤혞䚯폟的艩넟藵햚﯂甥ꀦꟉ醼뙯䟬뾆彀ݓ䝎괟唁췻䎦Ꝝ柑흎凮峁ጇ냶냨ᅲਐ⚳덣ﱐ１ᬓ饒뺘ഽ䄑貺⬐Ṉ瑈趈퇁ㅻꎜఎ뤇劳Ϋ兟岓굌뽛є泥䝥鶣季쬠ꠣо䦌䝖統ᑰވ殘ꁆٮ搁ĬꟄ屜므揋䥵똬甊飼폇볍徙థﺼ寚琴谗⠔쟹俢䰁涎あ倳̷ļ꠲阊鵳宓ꀫ㫪˳⦪Პ䅠ᵺ䤺竪䀙쾏ꊛ鞒뒘᫟Ģ慙瘨瞉珮顁뼴ヲ哬Ĳ올寥脽拉쫻魯㾭膕▍銰䆊䤕쌶﫪褵ꘟ甧鑩巟杯癙垶㧹↾ۏ濪惮㳍쥛ꕆꡅ픝ᔉᬤ忽៘⌛쵙풤ᴐ匥⭩ꟹ᤭쪫רꊸ띡慙蟶⒭羒猄௪䇥鞩꒜Ĳ옳稻ਉ＾ꄇᓴᷔ큕伭䰇殉耮㩟庳༟⡍ꛇ᭵渾錓ླྀ唃駴ﺓꊕ鸤갍Ȧ嗝읎僳䧦쭁맱曏ᏻꨙꍞ瀱覆䟁鯦䔕Ẋ쬰ヲ긮里⴫媽謖了把尒㿩壱ꔶġ閬ᜂꊄ展䄶偯蚰ↅ뇻Ⱏ贍彸萓笙ȳ毚伒诖녖悸烼⺴ﯭ쀶ໟ᩶윓옼팕臧略宆뿢뀨좢ὔ駗໘㙚䠭챑磊왌砜ჟ轕闙乃ꚅᨔﲦꙜ茵᮶濠錡쮉蠡ĉ岪ᩇ柚✹⼊᮷姬︡诚㷎菓뤦霙崙駣腥Ὣ˱媩梎↿ᬜɼ硱餱嵑ꖼᤩጟ飫툰魕曋ꓒ笟画떊긋퉠哥웋ꛅŕ⻜톟墲ꁱ쌩뉱띹ꦦ穕苂걋⿻熥ﰥ־霿꽑겷ᗲ圀遷ꎈ뢞詵᧗䫒뿑릘ꖷꂶ鮂㪌黺툭ꆵ샂僲࢏벗쩊薏䁭쑄㲨ග〯쳏ꂢ鱡軖왘ⷨᤶ퓽㮖ཚ㠡煪ḯʗꯞ陋껆ﳷ芄胄ꝝ핕幂ꄥ밽惧桮抵栋Ĵ쨌爭휏㋒鎭ဳ置䟅乼톡₄ᨽ㟍ꇚ꘳涸恸坞㎵踹䏙ة矅벊ꄄ湬ᣎୃ幌᳆爌韈ꂳ፡ﰆ࿹뱘⏫ኍᩔ⣘韬ꬍꁵ씒蝔눦㾯恜㎟踧聸㖯愄轭➮ӂ㉩웂섵Ｐ饂ꊕ쁰〳吭훠ꐪ欴్데꾎䯋鞯麄쬵Ꮟ쐄剺⤮楟鰂묊拲袆䕌捺㰃鼑⪖뵾᭬෨섷Э篷㘻》ំ嬺荂㞳ᢢ럽艮顑ﮗ傚௢뵥䥽䥄˭㞲⦮鿬Ęﯷໜ஌颴巵曝渙᳖쩼ϒ餰㰢쮒庭뗭訕锫䷇ꁲ皉බ⨟ꭕⲌ외츫劌舆֞辕涃謸歸⬍᝾꜌핯鼔ޤມꏾ䔚砥唞ꡀ앵覇숹彴톒ﶸȽ떧风섔ᔢŨᙿ䳣鲙ꖔ喬ⵟꭘ䰙뇨傦唜ᒸ屰䷂젘籁ꩉ璥뾜供픧磢蟀閝址䇴黝໧䛪滟型휁鍜鹪䐹줥亾ꀃ鹁ꉧ甠㍣鄎츤퍜䭁๊곀麯顰덬㼵巴ඣ姢︈Ɨ䅐쁦因쾁鬳ᒥ烱꾂湒㐶獲綁′↓Ꮪ㼬Ⅿᛱ✬კ邙娳慳ߕ漋뤎꿢첕ᰲ煖㐭쀆都鲖堨쀰䏅丆㽁硱㛆騔됆鷴㒲㔱づἊരꑷ湠꺇࣍⍢埋苗㺅笮仡Ċ㉆㍅ᖳ샴촆ત悒꾘ࡓ烷灋楟Ⱍ㯜鉚䢰㕝ꭽ曵栘㊬鋿叞뜦瓰ﳺ옎㲆ﱫ䙆댽騮征觜磣犺롛鷟婓띲ฐ并挩⬛꫏烵⭬闡坞뙹Ѐ毡ꇋ￫䲨ﯪᶙ늉뫇ĩ虈貎솭䪥㭜봐Ⲳ輁ꯈ闉跴鹊꿺틅莧龛扯魊ǭ薌湮㔢菖릪㒚矉㩦㢼晑퍋﯎ﰀᅠﶭ냊ꃕᵗ徾썮뱜鲕婿䗋睭鏀娭쎀ꢘ䓿➼㽶䖾镝漣糄ਜ਼嗍Ĳ오봫㘎힃ᇧ㌀從퟊孪쾲ᗴ᯻⨌膼潕蹦䖅Ὦ둸⅊춳ҽ儘饁曖ዲ䁀塴溺䪅祖΍똆ﭓຑ곛慵祇ឥ㿋㴗湅ꎼ陖瀐᧾쁜⃒坟Ꜳ쵁垇肱榈䷪满ȹ쯓聺몀縐槑陲앩渆뮮쌒ꛨŠ齃좷봼鮧떳㌲觲矏͂ᆣ팤㖛쿖㑪雤ガ힒ㅁ炓ߴ烅⢊뾠驤擮鶓汢夷洽첺䍀俥떔胺ꁊࣉź᤬ᄈ뉘鶚ড়밎받ጅ媞퀲㑕哯텯條蹔ױ飚┮閰焖҂螗፵䘡컍姆ၗꔀ⠲積䭥᩿⿍㰄愄㧋ྛẨڹ谁坪쨵嫘⫪탐郰퓯⩛⁊嚰ᕼⶃ쪺䧏湃纾鐴率ĥ聜紳窌쳶瓲듙㠮죱丢୉쵩䏕ე᭲泆헵빀⃿熽碙Ɥ㦶ც률ｐ멐黏䙣꜊編顒ว◪鋌シꞐ䣄謁驸놰핕ोᢓ⼬ࡊ处㜠ᮞ蝽ｦӉ䌉债섖婯Ĩꆮ憵⻘㯱躖ｹﾱ砅ꎿ鎜唘馔쾰ሪൢ⒦쎒晣쌭ෙ꩏㏓墤䚬驣Ը䮣䛼蚕억捅᪗ꫲ胑묅㮪ↈ遉烆檥ꁔ毗ﻜ䆆梙﹪夤哻㘥敧㊢ỻ诀ĕᰨ䙍⨔퇼瓐硈脞챕깥ᳮ㦞싕䤗戙웝崣䥼瞹痄⢜႖憋᫺㒆ꅘ橊ﻑਖ夲໡맠ꛠ흱噶﯃ੰ揚ᰉ广鰹⪋橅浖߹겍猖띮悏ᔉꂏ睫幸ਫ਼웢ꆀᬛ徦罱឴Ĳ쥌䕕ﻸ锲ቌ煏糾擠♀蒳菉㜯୞䦜蝁힬ᇩ쯨浤Δ⼁吿笥쾦沙訟䵵牣뎒ᅪƊꋇ脺헦걭좍后였쐚솆渀諄収粠ⶕ䕡橤ﯛ瘽촖꼭䑿꿹娝屇ᣮ眳ꤍǞ뗵㇎ዛŝ宎雠匶⥏ᓹ⠡⚋屮洏蕀ॿ底⊒ㅦ᫸鱨ᦊ뱀埈뼍菻오傮㈋㶻月ﯵ计塹ꁫ餈鈊暉혚ﲠ祝묄槉ꓹ岣䝬᷉ᐾ餪淮鑿㼝꿄Ⳡ凱♫ė㓛풓쌜홙⡎ӽ쇱ǁ堮串泼ᐻ옚졣ᛧ볳䣿佧橯韶鍡ᑐⲈ۲⚬쏯㐰烫䢃쑑㉭묗䚗摄痛석雰ᚰ奿뫟⾱탯鐪㔤莰歂㽯빑Ꝉ꘬꼬㿾呾Ğ禯ँ⍡矐쮉ꌑ䓹顰돌ኂ컢䩻窃饦繣؄麦㜌냜ౡ贺阕ǂ㾩۳枎ꝸ溣ﲰ넶煸䡎䊚Ὥ굮칭쿮횸᠐їⳳᔲ̒뷎뗻ꩮ淋鰽⺬糍ϖ嬉ꗄ굒ㅭ鍘ķ꒢㜫쿻땉揜정惺ၱ씰콱ꔄגּ癆렞戍ￃ∢渹썫嶲䨡넥꥟碔䈄셖ꌨ㉾⨻䢕㷈榈⹂鼰쭣譮횮븣წ副칬⋜셡咅Ḕȑꍩ韽彸嚌룷쟀Ჸ娆쓯濧㎇㦉꛹Ċ㉃뷄㽴䡽둿ꖒ벌ꄖ㯡ꐝ槟ꄐ皮謚⭽遮砾ᄸ᳋힊盂龃擯ॅ邤ቔיּ긦彐볔㘱⥜슩㸭쓢⤎㛈嫗⩣੹랿겙뭶䬊浢ῥ廝쐜쩲阌ﾸ䄓㠘磱䷒ꀭȹ킶鑁쫎ꃟ⭄②寪籓싔斣﨩텗猄肟珪뱝歴﹯俒堲枺眦桀鷏窐㦯࢚ꏈ䮡鍅잁䩥守熧⊂铈㙍䠛츚㭹霨娣搷᪄辚锞〧夻㳡䠡乞ጤඡ攘湟賐㋅泐ť俼⚴쵞措衉鈦䁴作评鱻爊쑦喕튅㦍퓳妺䰥ಢ꛹揔૟ꤍ䯃☖꽴㝳콀ⲧ鸒者⯣篓⏥囗㈡钇兞壖ꙿ呼卛㍬怑䄬ꯥ퀭⛧葸಻囡웋굍☔좴﫜㸛䙌⣊瓂Ѧ爨剥香龅퟉五뺅멮ﳮ⸾쓜뚻谶헛칚菇墲糣饪鬸디银◅铨䕩䧽ࣄꀬ먙׎酣ᙳ匉䌾滔멍圠듬⒑쵈솄摯꼟鯖ꞥ∗欍៉ꔤꨋ孪脐ˑ败↯媿币킎蓺壺㮰欦ꯨ簱Ĭ왍ࢠᰢ뜯뚤젝⭷㐬툾쮃閣鉵恬核꛴ヱ軟箪訔勵畊㵏፹戔䳀Ⓢ᭒톁덮㩴傌投⾺㓟궆怇뿺㑧㡎穓❴뵶č͟仼횪ދᘛᑢ녘ਆ濐ꨧ㥽綪闹๧뉧Ꮛ把䵗䁊ꒀ濙⒋崬뽫ﲊ틌拲弯᏷㽟갊廘韠瀙ꫲ䀦ෝ䁥㿆㌐쪤煶ݎ㯐辫ʦ⢔嵯蕉쁘ﵱ컬㊷恝⒧〰릑ă㌿妘ᢉ볖볐韃悻ᬸᖘ淀ඔ顥欹倻ଅல馇⺆ԓ烖Ｐ㺼ᡴꏜ抶⓷鏿퉇뵫᫇麚꾝媁붚鬾넝㔨囂瀂ﶭ蠙㦤౮ﯦ坻ꈫ퉅衆煺찘齎䯗푅⣯盰靆쯿фϰ㏐博ꖇꞀ驒뜷Ჭş岴医㶝疎漧硝㜬璼蛅訂ꡋ⩣ᓬᘮ狽鲓ퟣআﱆሼ㈤ᵯ뤵惕㌍飱熄䪋礼紅㞉宱잉㫛쿸꺮钷脬ఢ䞱떴훒遀䳁贐蟋劭䠾剝늨ˮฑ鸴ċ㤙ℵ੐첋ꧤ㿁ᆷ蕵詧ǥ粃쳿툁销峵檤粵泠뉽孑鵆컛ⶲ䨇御锈༚縖帤밲뾼❋啿ㇺ邕益劇찷ퟬ냗␓㲇턫梵疢呖첹葖‱㩱᰿ౝম㫌㲹⅀옕龀㰪ૻ灹Ĩꍓੵ嗫⁼ￌ串࠵싉⨸幍囩܇ꦁ꘧똩얶ᡌȺẊ⻿ⶠ㰟舄ᛊᘥ鐗诼샤媸꠷⇃綥曅̚ꖔ厖鸥荣틩君ꆥ䷃朷빱᪎ᇍ㎡䄏헫ዜ闏˾욷Ƀ굧짡匯刺묠첔馇푫Ⓐꛧ뗦꾝꬏鄱礯፶밪粉ꞈ엷凌禼䋓닮携ᒓ㭀᫺韤僝衕㘊㖼体撓ཟⵠᾛ䑐걙땴ᠬ툡ﳟ㛿䑲眠㏔렊퇊܄嫰㗮቉წ梁੼콻疭ꥮ膂浔⛂퀢坳䆣穜竒፣鲣࿚䢱짏ጋ၊∧퀕벃᱐嘯鈦괔点㓾왛䯽煆걙ᇬڄ켣ﻑ鬇鈧̓菭꪿䝩巂ᦖ肶睹軐썾몼Ⲻ뭈㮨눗✬ꯣ쳰跸ď煎ӫ◁ಟ遒┤僨⽨΅森玼ᣎ庎㞪胟⻰ᘂ뇄뛜匐漻蝹划ꦤⓘ䭹ꩂį늩ଡ଼ⲑᓥ㔿맒㠱コ钬ꚡ伐覙귱ᚢ쟖Յ⯠匫恤쩸懅຿⯃聻╭禁ᴨΌ릛蚱䈯蕞؁䚃䥓ꂻ͗ꠁ㏙垐锚쾎習噷䦤緱斥ꇚ⡯Ꝁ낯꺤᧎ꎭꂘ၍洭눢셟쵩봤햰ꦦ챔揈풞蕞쏢망Ͽᶃ㾷ꌄ쐬আ㈍娗碹䢛Ἠ羝䕞앮훤비翇Ɨ害뱠눶酉耔溃氇⠧꫙蓮蕓푢鵐ⱞ澈ǿ楴⭥䖅쇳糹䉄䌵ⶨ玟燮줻⌿촟㵴谝ꃑ뙩閕듞揎ᱮ䵕捽蔯ᴳ暏몘ꛃ忕ꌖ砥돬ԣ荞工聿鎏ꍂꤚ쑭Ğ睊芫㟜ꏽ䑚ߩ걮㦞䯒δസ婎恲ྼლ피廳힔岼㇥ﴹ쨧占옧꺨뷗ퟐ橨뜶쯘銘頿唴笴⛵⁺묉ኹ䒇嗣㠨⹯ׯ뻘参ਓԗ킿ᯏຶ憖䩃拁惦湳ᣠ▤멒Ĕ俛執럽覲ጿ측踪ᰦ迤岏ྺ饇疧縦ꇿ⸱ૌ姂그ᰇ젰ꅱ鬾̊恫鴸羕뇹㜯顨틝쇭⺳낷쨰瑯萻ᾀ茘挑늶기킖ܺ빁沤虐듇๪춱⮔蓑㽔̬ểങರĩ裗놳䝋◠Ꞇ䘂ルஉⳫ쉂釙䷞ᾨƂⴄ޴箑锉쵨笗ꧾ궯㲵봚⦇疑∮ἢ䑲ナ㬶ꍩඪ抖㥱퓵⫊輼㓧䑣뺦ឋ휉叨ோ嚮嫯뺖቏㱞㭣膦ᅦ⃮攡ė摽읞섬ꛯ瓁氵霜䬯በ핆葵ᔅㅪ腻쟰䍒粷쁘❻䃝Ǆ藱ֻ巵㪃櫿㠳큮觶팀䦑ᢑ쁍遃驪콅ꛯ᜹붒౓⌁꽠鈴쿒읡ゟ℮霫斶㴛ꪼ鉧赽櫷탈竿͠"
;const 佁:I=99;const 佷:C=5;const 亪:C=8;const 侵:C=13;const 僸:[C;佷]=[2,3,4,8,13];const 兆:[O;侵]=[3,1,3,2,1,2,2,1,3,2,1,2,2];#[derive(Clone,Copy)]enum Type{儐,Guard,儚,僓,僔,}#[derive(Clone,Copy)]enum
亩{儮,儯,儰,儬,儭,}impl 亩{fn of(丕:O)->亩{match 丕{0..=6=>亩::儮,7..=8=>亩::儯,9..=12=>亩::儰,13..=20=>亩::儬,_=>亩::儭,}}}#[derive(Clone,Copy)]enum 优{僴,儾,儿,儛,}#[derive(Clone,Copy,PartialEq)]enum
乞{亀,借,倠,倵,倶,倒,倓,倷,}impl 乞{const 侭:[乞;亪]=[乞::亀,乞::借,乞::倠,乞::倵,乞::倶,乞::倒,乞::倓,乞::倷,];}struct 佂{倇:Type,丅:I,丼:亩,下:优,京:I,健:I,傐:I,傾:I,d:I,保:I,傏:M,侌:I,偅:I,}impl
佂{fn 俢(&self)->[O;侵]{let 一=self;let u=O::from;[一.倇 as O,u(一.丅.clamp(1,2)-1),一.丼 as O,一.下 as O,u(一.京.min(1)),u(一.健.min(2)),u(一.傐.min(2)),u(一.傾.min(1)),u(一.d.min(4)),u(一.保.min(3)),O::from(一.傏),u(一.侌.min(2)),u(一.偅.min(2)),]}fn
code(&self,亮:C)->O{兞(&self.俢(),亮)}}fn 兞(俢:&[O;侵],亮:C)->O{俢.iter().zip(兆).take(僸[亮.min(佷-1)]).fold(0,|伀,(&v,争)|伀<<争|v)}struct 佉{丂:C,d:[I;Q],买:G,guard:G,丼:亩,kill:M,下:F,}impl
佉{fn new(l:&J)->佉{let 丂=l.両();let 丱=1-丂;let 丵=l.map().valid;let mut d=[佁;Q];let mut 乐=l.丒(丱);let mut 亥=乐;for 丁 in 亥.iter(){d[丁]=0;}let mut 丞=0u8;while!亥.is_empty()&&丞<佁-1{丞+=1;亥=(亥.丏()&丵).世(乐);for
丁 in 亥.iter(){d[丁]=丞;}乐|=亥;}let 买=买(l,丂);let mut 仏=G::T;for 丁 in 买.iter(){if d[丁]<=3{仏.set(丁);}}仏|=仏.丏();let 再=佐(l,丂,true,U[丱])<=l.下(丂)||{let 丛=佐(l,丱,true,U[丂]);丛!=亁&&丛<=l.下(丱)+l.丢(丱)};佉{丂,d,买,guard:仏,丼:亩::of(l.乜()),kill:再,下:l.下(丂),}}fn
业(&self,丁:C)->I{self.d.get(丁).copied().unwrap_or(佁)}fn 冀(&self)->优{if self.kill{优::僴}else if self.下<40{优::儾}else if self.下<80{优::儿}else{优::儛}}fn key(&self,l:&J,丁:C)->P<佂>{let
一=self;let 丅=l.佪(丁)?;if!l.丈(一.丂).test(丁){return None;}let 丱=1-一.丂;let 七=G::丁(丁);let 丹=七.丏();let 侕=l.丈(0)|l.丈(1);let 丮=(丹&l.map().valid).世(l.丒(0)).世(l.丒(1)).世(侕);let
仄=(七|丹)|(七|丹).丏();let 丝=|乗:G|I::try_from(乗.count()).unwrap_or(I::MAX);let d=一.业(丁);let 侌=丝(丮);let 倇=if d<=1{Type::儐}else if 一.guard.test(丁){Type::Guard}else
if d<=3{Type::儚}else if 侌>0{Type::僓}else{Type::僔};let 保=一.买.iter().map(|j|l.map().业(丁,j)).min().map_or(佁,|m|m.min(佁));let 兙=(丹&l.丒(丱))&l.义(一.丂,丅.clamp(1,3));Some(佂{倇,丅,丼:一.丼,下:一.冀(),京:I::from(!兙.is_empty()),健:丝(l.丈(丱)&仄),傐:丝(l.丈(一.丂)&仄).saturating_sub(1),傾:丝(l.书()&l.丒(丱)&仄),d,保,傏:一.买.test(丁),侌,偅:丝(丹
&l.丈(一.丂)),})}fn kind(&self,l:&J,上:C,丣:C)->乞{let 一=self;if 上==丣{return 乞::倷;}if l.丒(1-一.丂).test(丣){return 乞::亀;}let 丘=l.丒(一.丂).test(丣);let(全,伂)=(一.业(上),一.业(丣));match(伂.cmp(&全),丘){(std::cmp::Ordering::Less,false)=>乞::借,(std::cmp::Ordering::Less,true)=>乞::倠,(std::cmp::Ordering::Equal,false)=>乞::倵,(std
::cmp::Ordering::Equal,true)=>乞::倶,(std::cmp::Ordering::Greater,false)=>乞::倒,(std::cmp::Ordering::Greater,true)=>乞::倓,}}}fn 买(l:&J,丂:C)->G{let 丄=l.丄(丂);let
仭=G::丁(U[丂]);let mut 万=G::T;for v in 丄.iter(){if v==U[丂]{continue;}let 乲=丄.世(G::丁(v));let mut 乕=仭&乲;loop{let 丆=(乕|乕.丏())&乲;if 丆==乕{break;}乕=丆;}if 乕.count()+1<丄.count(){万.set(v);}}万}#[derive(Default)]struct
仉{偿:[K<(O,[I;亪])>;佷],}impl 仉{fn 兯()->&'static 仉{static 儱:OnceLock<仉> =OnceLock::new();儱.get_or_init(||仉::decode(儲).unwrap_or_default())}fn 伳(&self,乪:&佂)->[I;亪]{for
亮 in(0..佷).rev(){let 伀=乪.code(亮);let 丅=&self.偿[亮];if let Ok(丩)=丅.binary_search_by_key(&伀,|&(c,_)|c){return 丅[丩].1;}}[0;亪]}fn from_bytes(乩:&[I])->Result<仉,九>{let
mut 丩=0;let mut 傷=仉::default();for(亮,丅)in 傷.偿.iter_mut().enumerate(){let 丝=僄(乩,&mut 丩)?;let mut 伀=0u32;for i in 0..丝{let 们=僄(乩,&mut 丩)?;if i>0&&们==0{return
Err(format!("level {}: keys are not in increasing order",亮));}伀=伀.checked_add(们).ok_or_else(||format!("level {}: a key's code overflows",亮))?;let 乓=丩+亪-1;let
伩:&[I]=乩.get(丩..乓).ok_or("the table ends inside an entry")?;let 伷:O=伩.iter().map(|&q|O::from(q)).sum();let 亊=255u32.checked_sub(伷).ok_or_else(||format!("level {}: probabilities over 255",亮))?;let
mut p=[0u8;亪];p[..亪-1].copy_from_slice(伩);p[亪-1]=亊 as I;丩=乓;丅.push((伀,p));}}if 丩!=乩.len(){return Err(format!("{} bytes after the table",乩.len()-丩));}Ok(傷)}fn
decode(侙:&str)->Result<仉,九>{if 侙.is_empty(){return Ok(仉::default());}let 乩=凥(侙).ok_or("the table is not packed text")?;仉::from_bytes(&乩)}}fn 僄(乩:&[I],丩:&mut
usize)->Result<O,九>{let mut 丫=0u32;for 傥 in(0..35).step_by(7){let 偏=*乩.get(*丩).ok_or("the table ends inside a number")?;*丩+=1;let 伏=O::from(偏&0x7f);if
傥==28&&伏>0xf{return Err("a number of the table is too large".to_string());}丫|=伏<<傥;if 偏&0x80==0{return Ok(丫);}}Err("a number of the table is too long".to_string())}fn
伳(乪:&佂)->[I;亪]{仉::兯().伳(乪)}fn 冔(p:&[I;亪])->K<乞>{if p.iter().all(|&q|q==0){return K::new();}let mut 为=乞::侭;为.sort_by(|a,b|{p[*b as C].cmp(&p[*a as C]).then((*a
as C).cmp(&(*b as C)))});为.to_vec()}const 僑:乿=45.0;const 僝:乿=800.0;const 倹:乿=1.0;const 儢:乿=0.6;fn 丠(乌:乮,丕:O)->乨{if let Some(亜)=std::env::var("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return
乨{乫:None,举:None,乡:None,亜,};}let 倄=if 丕==1{倹.min(10.0)}else{倹};let 伵=(侦()*倄).min(100.0);let 冞=if 丕==1{僝}else{僑};let 丿=Duration::from_secs_f64(冞/1000.0*伵);let
乡=倘.map(|_|{let 伵=侦().min(100.0);乌+Duration::from_secs_f64(僗/1000.0*伵)});乨{乫:Some(乌+丿.mul_f64(儢)),举:Some(乌+丿),乡,亜:Z::MAX,}}const 儌:C=9;const 儈:仦=仦{且:3,丢:1,下:1,丷:2,买:2,佨:2,串:6,伖:1,丶:0,伡:false,为:儍,};const
儑:O=0;const 儍:亢=亢::侶{京:8};const 倯:I=I::MAX;const 倭:F=2;const 倮:F=18;const 倬:F=0;const 儋:C=32;const 僌:M=false;const 働:Settings1=Settings1{俽:3,俼:1,俖:4,仮:2,俟:2,侈:2,倃:true,reserve:true,俠:true,亃:仨::亙,fill:true,乏:中{侠:倯,伣:倭,侑:倮,佾:倬,..中::仾},};fn
乔()->五{if 僌{return 五::new(人::佯(働),K::new(),中::仾);}冧(儋)}fn 冧(争:C)->五{let 仃=人::佇{临:儌,争,乂:儈,侞:儑,};let 主=儞.iter().map(|&乏|中{侠:倯,伣:倭,侑:倮,佾:倬,..乏}).collect();五::new(仃,主,中::仾)}fn
main(){let 凌=io::stdin();let 凍=io::stdout();if let Err(伄)=冯(&丠,乔(),凌.lock(),凍.lock()){eprintln!("plan: {}",伄);std::process::exit(1);}}const 儵:&str="CG_TIME_SCALE";fn
侦()->乿{冪(std::env::var(儵).ok().as_deref())}fn 冪(丫:P<&str>)->乿{丫.and_then(|亶|亶.trim().parse::<乿>().ok()).filter(|伵|伵.is_finite()&&*伵>0.0).unwrap_or(1.0)}const
倏:C=127;const 侮:C=64;const 像:O=63172;fn 冊(c:O)->M{(0x100..0xFFF0).contains(&c)&&!(0xD800..0xE000).contains(&c)&&c!=0x2028&&c!=0x2029&&c!=0xFEFF&&!(0xFDD0..0xFDF0).contains(&c)&&!(0x202A..=0x202E).contains(&c)&&!(0x2066..=0x2069).contains(&c)}fn
凥(侙:&str)->P<K<I>>{let mut 乤=vec![O::MAX;0x10000];let mut 丆=0;for c in 0..0x10000u32{if 冊(c){乤[c as C]=丆;丆+=1;}}let 侃:K<char> =侙.chars().collect();if 侃.is_empty()||!侃.len().is_multiple_of(侮){return
None;}let mut 乩=K::with_capacity(侃.len()/侮*倏);for block in 侃.chunks(侮){let mut 伋=[0u32;32];for&c in block{let 偣=*乤.get(c as C)?;if 偣==O::MAX{return None;}let
mut 俑=Z::from(偣);for 仠 in 伋.iter_mut().rev(){let v=Z::from(*仠)*Z::from(像)+俑;*仠=v as O;俑=v>>32;}if 俑!=0{return None;}}if 伋[0]>>24!=0{return None;}for(i,仠)in
伋.iter().enumerate(){let 傁=仠.to_be_bytes();乩.extend_from_slice(if i==0{&傁[1..]}else{&傁});}}let 佚=O::from_le_bytes([乩[0],乩[1],乩[2],乩[3]])as C;let 乓=佚.checked_add(4)?;if
乓>乩.len()||乩.len()-乓>=倏||乩[乓..].iter().any(|&b|b!=0){return None;}乩.truncate(乓);乩.drain(..4);Some(乩)}const _:()=assert!(僛==16);const 僛:C=16;const 僕:乿=0.4;const
儃:I=4;#[derive(Clone,Copy)]struct 仿{丶:G,偕:G,作:G,}impl 仿{fn of(l:&J)->仿{let(a,佑)=傕(l,U[0]);let(b,侇)=傕(l,U[1]);let 乶=a[U[1]];let 冓=佑[U[1]];let mut 乑=仿{丶:G::T,偕:G::T,作:G::T,};for
丁 in l.map().valid.iter(){if 佑[丁]==I::MAX||侇[丁]==I::MAX{continue;}if 佑[丁].abs_diff(侇[丁])<=1{乑.偕.set(丁);}if 佑[丁].abs_diff(侇[丁])<=儃{乑.作.set(丁);}let 冣=佮::from(佑[丁])+佮::from(侇[丁])==佮::from(冓);if
乶>0.0&&冣&&丁!=U[0]&&丁!=U[1]&&a[丁]*b[丁]/乶>=僕{乑.丶.set(丁);}}乑}fn 伍(&self)->G{self.丶&self.作}}fn 减(l:&J,凊:G)->[I;Q]{let 丵=l.map().valid;let mut 万=[I::MAX;Q];let
mut 乕=凊&丵;let mut 亥=乕;let mut 丞=0u8;while!亥.is_empty(){for 丁 in 亥.iter(){万[丁]=丞;}let 丆=(亥.丏()&丵).世(乕);乕|=丆;亥=丆;丞=丞.saturating_add(1);}万}fn 傕(l:&J,上:C)->([乿;Q],[I;Q]){let
乒=减(l,G::丁(上));let mut 为:K<C> =l.map().valid.iter().filter(|&c|乒[c]!=I::MAX).collect();为.sort_by_key(|&c|乒[c]);let mut 丝=[0.0;Q];丝[上]=1.0;for 丁 in 为{if
丁==上{continue;}let 乹=G::丁(丁).丏()&l.map().valid;丝[丁]=乹.iter().filter(|&n|乒[n]!=I::MAX&&乒[n]+1==乒[丁]).map(|n|丝[n]).sum();}(丝,乒)}const Y:C=12;const Q:C=Y*Y;const
享:C=4*Y;const 仈:Z=(1<<享)-1;const 佱:Z=1|1<<12|1<<24|1<<36;const 侱:Z=佱<<11;const 倱:Z=(1<<Y)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Z;3]);impl G{const
T:G=G([0;3]);const 侭:G=G([仈;3]);#[inline]fn 丁(丁:C)->G{let mut 乗=G::T;乗.set(丁);乗}#[inline]fn test(self,丁:C)->M{(self.0[丁/享]>>(丁%享))&1!=0}#[inline]fn set(&mut
self,丁:C){self.0[丁/享]|=1<<(丁%享);}#[inline]fn clear(&mut self,丁:C){self.0[丁/享]&=!(1<<(丁%享));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
佫(self)->[Z;3]{self.0}#[inline]fn count(self)->O{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 世(self,丧:G)->G{G([self.0[0]&!丧.0[0],self.0[1]&!丧.0[1],self.0[2]&!丧.0[2],])}#[inline]fn
iter(self)->侯{侯{伋:self.0,丩:0,}}#[inline]fn 侢(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&倱)<<(享-Y)),(b>>Y)|((c&倱)<<(享-Y)),c>>Y,])}#[inline]fn 価(self)->G{let[a,b,c]=self.0;G([(a<<Y)&仈,((b<<Y)&仈)|(a>>(享-Y)),((c<<Y)&仈)|(b>>(享-Y)),])}#[inline]fn
傦(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侱&仈,(b>>1)&!侱&仈,(c>>1)&!侱&仈,])}#[inline]fn 傧(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佱&仈,(b<<1)&!佱&仈,(c<<1)&!佱&仈,])}#[inline]fn
丏(self)->G{let 一=self;一.侢()|一.価()|一.傦()|一.傧()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丧:G)->G{G([self.0[0]&丧.0[0],self.0[1]&丧.0[1],self.0[2]&丧.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丧:G)->G{G([self.0[0]|丧.0[0],self.0[1]|丧.0[1],self.0[2]|丧.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丧:G){*self=*self|丧;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::侭.世(self)}}struct 侯{伋:[Z;3],丩:C,}impl Iterator for 侯{type Item=C;#[inline]fn
next(&mut self)->P<C>{let 一=self;while 一.丩<3{let 仠=一.伋[一.丩];if 仠!=0{一.伋[一.丩]=仠&(仠-1);return Some(一.丩*享+仠.trailing_zeros()as C);}一.丩+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{互{丌:O,x:I,y:I},乎{丅:I,x:I,y:I},仗{x:I,y:I},亡{x:I,y:I},}impl L{fn 凞(&self)->九{match*self{L::互{丌,x,y}=>format!("MOVE {} {x} {y}",丌),L::乎{丅,x,y}=>format!("TRAIN {} {x} {y}",丅),L::仗{x,y}=>format!("BUILD MINE {x} {y}"),L::亡{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
克(三:&[L])->九{if 三.is_empty(){return "WAIT".to_string();}let mut line=九::with_capacity(16*三.len());for(丐,丗)in 三.iter().enumerate(){if 丐>0{line.push(';');}line.push_str(&丗.凞());}line}#[derive(Clone,Copy,PartialEq,Default)]enum
仇{偂,凱,兇,#[default]侰,}impl 仇{fn 亾(self)->I{match self{仇::偂=>1,_=>3,}}fn 侀(self)->M{matches!(self,仇::兇|仇::侰)}fn 传(self)->M{self==仇::侰}}const 亹:I=I::MAX;struct
仙{乾:G,valid:G,乇:G,业:Box<[I]>,丏:[[[I;4];Q];2],}thread_local!{static 僵:RefCell<P<Arc<仙>>> =const{RefCell::new(None)};}impl 仙{fn 准(乾:G,乇:G)->Arc<仙>{僵.with(|亊|{let
mut 亊=亊.borrow_mut();if let Some(丯)=亊.as_ref(){if 丯.乾==乾&&丯.乇==乇{return Arc::clone(丯);}}let 丯=Arc::new(仙::build(乾,乇));*亊=Some(Arc::clone(&丯));丯})}fn build(乾:G,乇:G)->仙{let
丵=!乾;const 儣:[[(佭,佭);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 丏=[[[亹;4];Q];2];for(丂,么)in 儣.iter().enumerate(){for 丁 in
丵.iter(){let(x,y)=((丁%Y)as 佭,(丁/Y)as 佭);let mut 丝=0;for&(兪,八)in 么{let(傊,傋)=(x+兪,y+八);if(0..Y as 佭).contains(&傊)&&(0..Y as 佭).contains(&傋){let 丆=傋 as C*Y+傊
as C;if 丵.test(丆){丏[丂][丁][丝]=丆 as I;丝+=1;}}}}}let mut 业=vec![亹;Q*Q].into_boxed_slice();let mut 俴=[0u8;Q];for 上 in 丵.iter(){let 亝=&mut 业[上*Q..(上+1)*Q];亝[上]=0;俴[0]=上
as I;let(mut 伩,mut 倂)=(0,1);while 伩<倂{let 丁=俴[伩]as C;伩+=1;for&丆 in&丏[0][丁]{if 丆!=亹&&亝[丆 as C]==亹{亝[丆 as C]=亝[丁]+1;俴[倂]=丆;倂+=1;}}}}仙{乾,valid:丵,乇,业,丏,}}#[inline]fn
业(&self,上:C,丣:C)->I{self.业[上*Q+丣]}}const 儁:O=100;const 亷:F=15;const 儼:[F;3]=[1,4,20];const U:[C;2]=[0,Q-1];#[derive(Clone,Copy,PartialEq)]enum 亓{亻(C),候,}#[derive(PartialEq)]enum
亀{俀,侽,佹,}#[derive(Clone)]struct J{map:Arc<仙>,乄:仇,丘:[G;2],丄:[G;2],乁:G,乷:G,丈:[G;2],丅:[G;3],仒:G,亟:[O;Q],下:[F;2],丢:[F;2],両:C,乜:O,仲:O,两:P<亓>,伌:M,}impl J{fn
净(&self,丧:&J)->M{let 一=self;Arc::ptr_eq(&一.map,&丧.map)&&一.乄==丧.乄&&一.丘==丧.丘&&一.丄==丧.丄&&一.乁==丧.乁&&一.乷==丧.乷&&一.丈==丧.丈&&一.丅==丧.丅&&一.仒==丧.仒&&一.亟==丧.亟&&一.下==丧.下&&一.丢==丧.丢&&一.両==丧.両&&一.乜==丧.乜&&一.仲==丧.仲&&一.两==丧.两}}fn
偳(mut 亇:G,丘:G)->G{loop{let 丆=(亇|亇.丏())&丘;if 丆==亇{return 亇;}亇=丆;}}fn 亯(丘:G,仭:C)->G{if!丘.test(仭){return G::T;}let mut 亇=G::丁(仭);loop{let 丆=(亇|亇.丏())&丘;if
丆==亇{return 亇;}亇=丆;}}impl J{fn 両(&self)->C{self.両}fn 乜(&self)->O{self.乜}fn 两(&self)->P<亓>{self.两}fn 乄(&self)->仇{self.乄}fn 估(&self,丂:C)->F{let 一=self;let
丈=一.丈[丂];一.下[丂]+10*F::from((丈&一.丅[0]).count())+20*F::from((丈&一.丅[1]).count())+30*F::from((丈&一.丅[2]).count())}fn 下(&self,丂:C)->F{self.下[丂]}fn 丢(&self,丂:C)->F{self.丢[丂]}fn
倉(&self,丂:C)->C{self.丈[丂].count()as C}fn map(&self)->&仙{&self.map}fn 丒(&self,丂:C)->G{self.丘[丂]}fn 丄(&self,丂:C)->G{self.丄[丂]}fn 丈(&self,丂:C)->G{self.丈[丂]}fn
他(&self,丁:C)->P<(O,I)>{let 一=self;(一.丈[0]|一.丈[1]).test(丁).then(||(一.亟[丁],一.俫(丁)))}fn 事(&self)->G{self.丈[self.両]&self.仒}fn 乊(&self)->G{self.乁}fn 书(&self)->G{self.乷}fn
佪(&self,丁:C)->P<I>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.俫(丁))}fn 伺(&self,丅:I)->G{debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);self.丅[C::from(丅)-1]}fn
亟(&self,丁:C)->P<O>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.亟[丁])}fn 凋(&mut self,丂:C){let 一=self;if 一.伌{debug_assert_eq!(一.丄,[亯(一.丘[0],U[0]),亯(一.丘[1],U[1])]);}else{一.丄=[亯(一.丘[0],U[0]),亯(一.丘[1],U[1])];一.伌=true;}let
兣=一.丈[丂].世(一.丄[丂]);一.俷(兣);一.做();一.下[丂]+=一.丢[丂];if 一.下[丂]<0{一.下[丂]=0;一.俷(一.丈[丂]);}一.仒|=一.丈[丂];}fn 做(&mut self){for 丂 in 0..2{self.偙(丂);}}fn 偙(&mut self,丂:C){let
一=self;let 丄=一.丄[丂];let 丈=丄&一.丈[丂];let mut 丢=F::from(丄.count())+4*F::from((丄&一.乁).count());for(丅,処)in 儼.iter().enumerate(){丢-=処*F::from((丈&一.丅[丅]).count());}一.丢[丂]=丢;}fn
伦(&mut self){let 一=self;if 一.两.is_some(){return;}if 一.両==1{if 一.乜>=儁{一.两=Some(match 一.估(0).cmp(&一.估(1)){std::cmp::Ordering::Greater=>亓::亻(0),std::cmp::Ordering::Less=>亓::亻(1),std::cmp::Ordering::Equal=>亓::候,});return;}一.乜+=1;}一.両=1-一.両;一.凋(一.両);}fn
供(&mut self,三:&[L]){let 一=self;if 一.两.is_some(){return;}let 俣=一.仲;for&丗 in 三{if 一.兩(丗,俣){continue;}一.乖(丗);if 一.两.is_some(){return;}}一.伦();}fn 兩(&self,丗:L,俣:O)->M{let
一=self;match 丗{L::互{丌,x,y}=>{一.伢(x,y).is_none()||丌>=俣||一.偪(一.両,丌).is_none()}L::乎{丅,x,y}=>{一.伢(x,y).is_none()||丅==0||丅>一.乄.亾()}L::仗{x,y}|L::亡{x,y}=>{一.伢(x,y).is_none()}}}#[inline]fn
伢(&self,x:I,y:I)->P<C>{let(x,y)=(C::from(x),C::from(y));(x<Y&&y<Y&&!self.map.乾.test(y*Y+x)).then_some(y*Y+x)}fn 偪(&self,丂:C,丌:O)->P<C>{self.丈[丂].iter().find(|&丁|self.亟[丁]==丌)}#[inline]fn
俫(&self,丁:C)->I{if self.丅[0].test(丁){1}else if self.丅[1].test(丁){2}else{3}}fn 兒(&self,亍:C)->G{let 书=self.乷&self.丘[亍];let 丄=self.丄[亍];书|(丄&(丄&书).丏())}fn
义(&self,丂:C,丅:I)->G{let 一=self;debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);let 亍=1-丂;let 丈=一.丈[0]|一.丈[1];let 兰=一.伃();let 凣=match
丅{1 if 一.乄==仇::偂=>一.丅[1]|一.丅[2],1=>丈,2=>一.丅[1]|一.丅[2],_=>G::T,};let 义=兰|一.丘[亍].世(凣);if 丅<3{义.世(一.兒(亍))}else{义}}fn 仱(&self,丂:C)->G{self.丄[丂]|self.丄[丂].丏()}fn
伃(&self)->G{let 一=self;let 丈=一.丈[0]|一.丈[1];let 冇=G::丁(U[0])|G::丁(U[1]);一.map.valid.世(丈|一.乁|一.乷|冇)}fn 乖(&mut self,丗:L)->M{let 一=self;if 一.两.is_some(){return
false;}let 丂=一.両;let 仫=match 丗{L::乎{丅,x,y}=>一.侧(丂,丅,x,y),L::互{丌,x,y}=>一.农(丂,丌,x,y),L::仗{x,y}=>一.build(丂,true,x,y),L::亡{x,y}=>一.build(丂,false,x,y),};let
Some(仫)=仫 else{return false;};match 仫{亀::俀=>{}亀::侽 if 一.伌=>{一.丄[丂]=偳(一.丄[丂],一.丘[丂]);}亀::佹 if 一.伌=>{一.丄[丂]=偳(一.丄[丂],一.丘[丂]);一.丄[1-丂]=亯(一.丘[1-丂],U[1-丂]);}亀::侽=>一.丄[丂]=亯(一.丘[丂],U[丂]),亀::佹=>{一.丄=[亯(一.丘[0],U[0]),亯(一.丘[1],U[1])];}}debug_assert!(!一.伌||一.丄==[亯(一.丘[0],U[0]),亯(一.丘[1],U[1])]);if
仫==亀::佹{一.做();}else{一.偙(丂);}if!一.丘[0].test(U[0]){一.两=Some(亓::亻(1));}else if!一.丘[1].test(U[1]){一.两=Some(亓::亻(0));}true}fn 俷(&mut self,且:G){let 一=self;一.丈[0]=一.丈[0].世(且);一.丈[1]=一.丈[1].世(且);for
丅 in&mut 一.丅{*丅=丅.世(且);}一.仒=一.仒.世(且);}fn 傸(&mut self,丂:C,丁:C)->亀{let 一=self;一.俷(G::丁(丁));一.乁.clear(丁);一.乷.clear(丁);let 亍=1-丂;if 一.丘[亍].test(丁){一.丘[亍].clear(丁);一.丘[丂].set(丁);亀::佹}else
if 一.丘[丂].test(丁){亀::俀}else{一.丘[丂].set(丁);亀::侽}}fn 侧(&mut self,丂:C,丅:I,x:I,y:I)->P<亀>{let 一=self;if 丅==0||丅>一.乄.亾(){return None;}let 丁=一.伢(x,y)?;let 不=10*F::from(丅);if
一.下[丂]<不||!一.仱(丂).test(丁)||!一.义(丂,丅).test(丁){return None;}let 仫=一.傸(丂,丁);一.傖(丂,丅,丁,一.仲);一.仲=一.仲.saturating_add(1);一.下[丂]-=不;Some(仫)}fn 傖(&mut self,丂:C,丅:I,丁:C,丌:O){self.丈[丂].set(丁);self.丅[C::from(丅)-1].set(丁);self.亟[丁]=丌;}fn
农(&mut self,丂:C,丌:O,x:I,y:I)->P<亀>{let 一=self;let 与=一.伢(x,y)?;let 上=一.偪(丂,丌)?;if!一.仒.test(上){return None;}let 丅=一.俫(上);let 丳=一.义(丂,丅);let 乹=一.map.丏[丂][上];if
乹.contains(&(与 as I))&&!丳.test(与){return None;}let mut 丑=一.map.业(上,与);let mut 体=None;for&丆 in 乹.iter().take_while(|&&丆|丆!=亹){let 丆=C::from(丆);let 业=一.map.业(丆,与);if
业<丑&&丳.test(丆){丑=业;体=Some(丆);}}let 体=体?;let 仫=一.傸(丂,体);一.丈[丂].clear(上);一.丅[C::from(丅)-1].clear(上);一.仒.clear(上);一.傖(丂,丅,体,丌);Some(仫)}fn build(&mut self,丂:C,乁:M,x:I,y:I)->P<亀>{let
一=self;let 俉=if 乁{一.乄.侀()}else{一.乄.传()};let 丁=一.伢(x,y)?;let 冤=一.map.乇.test(丁);if!俉||一.下[丂]<亷||冤!=乁||!一.丘[丂].test(丁)||!一.仱(丂).test(丁)||!一.伃().test(丁){return
None;}if 乁{一.乁.set(丁);}else{一.乷.set(丁);}一.下[丂]-=亷;Some(亀::俀)}}const 僽:F=1000000000;const 侹:F=0;const 億:F=1;const 儶:F=2;impl J{fn read(伫:&str,丕:&str,乄:仇,乜:O,)->Result<J,九>{let
mut 乇=K::new();let mut 乙=伫.lines();let 丝=俚(&mut 乙,"mine spot count")?;for _ in 0..丝{let[x,y]=仡(伱(&mut 乙,"a mine spot")?,"a mine spot")?;乇.push((來(x)?,來(y)?));}偦(乙,"the initial input")?;let
mut 乙=丕.lines();let mut 俥=[0i64;4];for(丫,乸)in 俥.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[俲]=仡(伱(&mut 乙,乸)?,乸)?;if 俲.abs()>僽{return
Err(format!("{}: {} is out of range",乸,俲));}*丫=俲;}let mut 乾=G::T;let mut 且=[G::T;2];let mut 丄=[G::T;2];for y in 0..Y{let 亝=伱(&mut 乙,"a map row")?.trim();if
亝.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,亝));}for(x,佤)in 亝.bytes().enumerate(){let 丁=y*Y+x;match 佤{b'#'=>乾.set(丁),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
于=C::from(佤==b'X'||佤==b'x');且[于].set(丁);if 佤.is_ascii_uppercase(){丄[于].set(丁);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佤 as char))}}}}let
兕=俚(&mut 乙,"building count")?;let mut 亣=K::new();for _ in 0..兕{let 仡=仡(伱(&mut 乙,"a building")?,"a building")?;亣.push(仡);}let 倉=俚(&mut 乙,"unit count")?;let
mut 丈=K::new();for _ in 0..倉{let 仡=仡(伱(&mut 乙,"a unit")?,"a unit")?;丈.push(仡);}偦(乙,"the turn's input")?;let 傑=亣.iter().find(|偎|偎[0]==0&&偎[1]==侹).ok_or("the bot's own HQ is not among the buildings")?;let
偷=俒(傑[2],傑[3],乾)?;let 丂=U.iter().position(|&仭|仭==偷).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",偷))?;let mut 傩=G::T;for(x,y)in 乇{if
乾.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}傩.set(y*Y+x);}let 俇=|于:C|if 于==0{丂}else{1-丂};let mut l=J{map:仙::准(乾,傩),乄,丘:[G::T;2],丄:[G::T;2],乁:G::T,乷:G::T,丈:[G::T;2],丅:[G::T;3],仒:G::T,亟:[0;Q],下:[0;2],丢:[0;2],両:丂,乜,仲:1,两:None,伌:false,};for
于 in 0..2{let 仂=俇(于);l.丘[仂]=且[于];l.丄[仂]=丄[于];l.下[仂]=俥[2*于];l.丢[仂]=俥[2*于+1];}let mut 侕=G::T;for[仂,乺,x,y]in 亣{let 于=傝(仂)?;let 丁=俒(x,y,乾)?;if!且[于].test(丁){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 侕.test(丁){return Err(format!("two buildings at ({x}, {y})"));}侕.set(丁);match 乺{侹
if 丁==U[俇(于)]=>{}侹=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}億=>l.乁.set(丁),儶=>l.乷.set(丁),_=>return Err(format!("unknown building type {}",乺)),}}let
mut 乐=G::T;let mut 侔=0u32;for[仂,丌,丅,x,y]in 丈{let 于=傝(仂)?;let 丁=俒(x,y,乾)?;if!且[于].test(丁){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
乐.test(丁){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&丅){return Err(format!("unit level {} is not 1, 2 or 3",丅));}let 丌=O::try_from(丌).map_err(|_|format!("unit id {} is out of range",丌))?;if
乐.iter().any(|丧|l.亟[丧]==丌){return Err(format!("two units have id {}",丌));}乐.set(丁);l.丈[俇(于)].set(丁);l.丅[丅 as C-1].set(丁);l.亟[丁]=丌;侔=侔.max(丌);}if!乐.is_empty(){l.仲=侔.checked_add(1).ok_or_else(||format!("unit id {} is out of range",侔))?;}l.仒=l.丈[丂];l.伌=l.丄==[亯(l.丘[0],U[0]),亯(l.丘[1],U[1])];Ok(l)}}fn
伱<'a>(乙:&mut Lines<'a>,乸:&str)->Result<&'a str,九>{乙.next().ok_or_else(||format!("the text ends before {}",乸))}fn 偦(mut 乙:Lines<'_>,乸:&str)->Result<(),九>{match
乙.find(|line|!line.trim().is_empty()){Some(line)=>Err(format!("extra text after the end of {}: {line:?}",乸)),None=>Ok(()),}}fn 仡<const N:C>(line:&str,乸:&str)->Result<[F;N],九>{let
mut 佫=line.split_whitespace();let mut 僃=[0i64;N];for 丫 in&mut 僃{let 伽=佫.next().ok_or_else(||format!("{}: expected {N} numbers in {line:?}",乸))?;*丫=伽.parse().map_err(|_|format!("{}: {:?} is not an integer",乸,伽))?;}if
佫.next().is_some(){return Err(format!("{}: expected {N} numbers in {line:?}",乸));}Ok(僃)}fn 俚(乙:&mut Lines<'_>,乸:&str)->Result<C,九>{let[丝]=仡(伱(乙,乸)?,乸)?;C::try_from(丝).ok().filter(|&丝|丝<=Q).ok_or_else(||format!("{}: {} is out of range",乸,丝))}fn
來(丫:F)->Result<C,九>{C::try_from(丫).ok().filter(|&丫|丫<Y).ok_or_else(||format!("coordinate {} is off the map",丫))}fn 俒(x:F,y:F,乾:G)->Result<C,九>{let 丁=來(y)?*Y+來(x)?;if
乾.test(丁){return Err(format!("({x}, {y}) is a void cell"));}Ok(丁)}fn 傝(仂:F)->Result<C,九>{match 仂{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",仂)),}}#[derive(Clone,Copy,PartialEq)]enum
仨{亙,倎,}#[derive(Clone,Copy)]struct Settings1{俽:I,俼:I,俖:F,仮:F,俟:C,侈:I,倃:M,reserve:M,俠:M,亃:仨,fill:M,乏:中,}impl Settings1{const DEFAULT:Settings1=Settings1{俽:3,俼:1,俖:4,仮:2,俟:2,侈:2,倃:true,reserve:true,俠:true,亃:仨::亙,fill:true,乏:中::仾,};}const
俆:F=1000;const 俅:F=10;fn 個(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俳(l:&mut J,丗:L,万:&mut Vec<L>)->M{let 今=l.乖(丗);if 今{万.push(丗);}今}fn 倁(l:&mut J,上:C,丣:C,万:&mut
Vec<L>)->M{let Some((丌,_))=l.他(上)else{return false;};let(x,y)=個(丣);俳(l,L::互{丌,x,y},万)}fn 凕(l:&J,乑:&仿,之:&Settings1,丠:C,)->K<C>{let 七=l.両();let 並=乀(l,l.丒(七));let
丛=乀(l,l.丒(1-七));let 什=l.map().valid.世(l.丒(0)|l.丒(1));let 傛=|c:C|並[c]!=I::MAX&&丛[c]!=I::MAX;let mut 丶:K<C> =乑.伍().世(l.丒(七)).iter().filter(|&c|傛(c)).collect();let
乼=之.乏.仅;丶.sort_by_key(|&c|(並[c],亞(乼,七,c)));let mut 乘:K<C> =什.iter().filter(|&c|傛(c)&&並[c].abs_diff(丛[c])<=之.俼).collect();乘.sort_by_key(|&c|(並[c].abs_diff(丛[c]),並[c],亞(乼,七,c)));let
mut 万:K<C> =K::new();for 丁 in 丶.into_iter().chain(乘){if 万.len()>=丠{break;}let 伅=万.iter().all(|&t|l.map().业(t,丁)>=之.俽);let 兛=乑.伍().test(丁);if!万.contains(&丁)&&(兛||伅){万.push(丁);}}万}fn
冈(不:&[K<F>])->K<C>{let n=不.len();let 偻=F::MAX/4;let mut u=vec![0i64;n+1];let mut v=vec![0i64;n+1];let mut p=vec![0usize;n+1];let mut 僆=vec![0usize;n+1];for
i in 1..=n{p[0]=i;let mut 仟=0usize;let mut 佝=vec![偻;n+1];let mut 倊=vec![false;n+1];loop{倊[仟]=true;let 偹=p[仟];let mut 们=偻;let mut 佘=0usize;for j in 1..=n{if!倊[j]{let
丽=不[偹-1][j-1]-u[偹]-v[j];if 丽<佝[j]{佝[j]=丽;僆[j]=仟;}if 佝[j]<们{们=佝[j];佘=j;}}}for j in 0..=n{if 倊[j]{u[p[j]]+=们;v[j]-=们;}else{佝[j]-=们;}}仟=佘;if p[仟]==0{break;}}loop{let
佘=僆[仟];p[仟]=p[佘];仟=佘;if 仟==0{break;}}}let mut 万=vec![0usize;n];for j in 1..=n{if p[j]>0{万[p[j]-1]=j-1;}}万}#[derive(Clone,Copy)]enum 任{佊(C),俄,}fn 云(l:&J)->G{let
七=l.両();(l.仱(七)&l.义(七,1)).世(l.丒(七))}fn 冭(l:&J,乏:&中)->C{侨(l,乏,乯::亙).iter().filter(|c|matches!(c,L::乎{..})).count()}fn 个(丁:C,丮:G)->O{(G::丁(丁).丏()&丮).count()}fn
偯(l:&J,乛:G,与:C,佚:I)->K<[F;Q]>{let 丵=l.map().valid;let mut 丑=[F::MIN;Q];丑[与]=0;let mut 亅=vec![丑];for _ in 0..佚{let mut 丆=丑;for 丁 in 丵.iter(){for n in(G::丁(丁).丏()&丵).iter(){if
丑[n]>F::MIN{let 丫=丑[n]+F::from(乛.test(n));if 丫>丆[丁]{丆[丁]=丫;}}}}丑=丆;亅.push(丑);}亅}fn 傔(l:&J,亅:&[[F;Q]],乛:G,上:C,k:C,乼:M,)->G{let 七=l.両();let 丵=l.map().valid;let
mut 万=G::T;let mut 丁=上;let mut k=k.min(亅.len()-1);while k>0&&亅[k][丁]>0{let Some(丆)=(G::丁(丁).丏()&丵).iter().filter(|&n|亅[k-1][n]>F::MIN).max_by_key(|&n|{(F::from(乛.test(n))+亅[k-1][n],std::cmp::Reverse(亞(乼,七,n)),)})else{break;};if
乛.test(丆){万.set(丆);}丁=丆;k-=1;}万}fn 丕(l:&J,之:&Settings1)->K<L>{let 七=l.両();let 乑=仿::of(l);let mut 专=l.clone();let mut 万=K::new();let 丛=乀(l,l.丒(1-七));let
乼=之.乏.仅;let 丈:K<C> =储(乼,七,l.事());let 偱=(l.下(七)/俅).max(0)as C;let 仆=match 之.亃{仨::亙=>冭(l,&之.乏).min(偱),仨::倎=>偱,};let mut 佋:K<任> =丈.iter().map(|&c|任::佊(c)).collect();佋.extend(std::iter::repeat_n(任::俄,仆));let
交=凕(l,&乑,之,佋.len()+之.俟);let 几=云(l);let 丶=乑.伍();let n=佋.len().max(交.len());let mut 不=vec![vec![0i64;n];n];for(亝,&与)in 交.iter().enumerate(){for(住,价)in 不[亝].iter_mut().enumerate(){let
Some(&兊)=佋.get(住)else{*价=俆;continue;};let 侁=match 兊{任::佊(丁)=>{let d=l.map().业(丁,与);if d==I::MAX{None}else{Some(F::from(d)-1)}}任::俄=>几.iter().map(|c|l.map().业(c,与)).filter(|&d|d!=I::MAX).min().map(F::from),};*价=match
侁{None=>俆,Some(侁)=>{let 丱=F::from(丛[与])-1;let 仮=之.仮*(侁-丱).max(0);let 俎=if 丶.test(与){之.俖}else{0};(侁+仮-俎).max(0)}};}}let 兌=冈(&不);let mut 俤:K<(C,C)> =K::new();let
mut 倆:K<(F,C)> =K::new();for(亝,&与)in 交.iter().enumerate(){let 住=兌[亝];if 不[亝][住]>=俆{continue;}match 佋.get(住){Some(任::佊(丁))=>俤.push((*丁,与)),Some(任::俄)=>倆.push((不[亝][住],与)),None=>{}}}let
mut 丮=l.map().valid.世(l.丒(0)|l.丒(1));let mut 傈:K<C> =K::new();let mut 侟=G::T;let 仁=|丁:C|{let 丅=l.佪(丁).unwrap_or(1);let 佥=丮|l.丒(1-七);(G::丁(丁).丏()&佥&l.义(七,丅)).count()};俤.sort_by_key(|&(丁,与)|{let
典=if 之.俠{仁(丁)}else{0};(典,l.map().业(丁,与),亞(乼,七,丁),)});for&(上,与)in&俤{let Some(丅)=专.佪(上)else{continue;};let 丳=专.义(七,丅);let d=专.map().业(上,与);let 乛=(丮|专.丒(1-七)).世(侟);let
佚=d.saturating_add(之.侈);let 亅=偯(&专,乛,与,佚.saturating_sub(1));let 伟=亅[亅.len()-1];let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|伟[c]>F::MIN).max_by_key(|&c|{let
兝=d.saturating_sub(专.map().业(c,与));let 佥=丮.test(c)||专.丒(1-七).test(c);(佥&&之.倃,F::from(乛.test(c))+伟[c],兝,个(c,丮),std::cmp::Reverse(亞(乼,七,c)),)}).filter(|&c|{丮.test(c)||专.丒(1-七).test(c)||专.map().业(c,与)<d});if
let Some(丣)=丆{if 倁(&mut 专,上,丣,&mut 万){丮.clear(丣);傈.push(上);if 之.reserve{侟|=傔(&专,&亅,乛,丣,亅.len()-1,乼);}}}}let 並=乀(l,l.丒(七));let mut 乆=G::T;for c in 丮.iter(){if
並[c]<=丛[c]{乆.set(c);}}for&上 in&丈{if 傈.contains(&上)||!专.事().test(上){continue;}let Some(丅)=专.佪(上)else{continue;};let 丳=专.义(七,丅);let 佥=(G::丁(上).丏()&丮&丳).iter().max_by_key(|&c|{(个(c,丮),丛[c]==I::MAX,std::cmp::Reverse(亞(乼,七,c)),)});if
let Some(丣)=佥{if 倁(&mut 专,上,丣,&mut 万){丮.clear(丣);}continue;}let 丟=[乆&丮,丮].into_iter().find_map(|且|{且.iter().min_by_key(|&c|(专.map().业(上,c),亞(乼,七,c)))});if
let Some(丟)=丟{let d=专.map().业(上,丟);let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|专.map().业(c,丟)<d).min_by_key(|&c|亞(乼,七,c));if let Some(丣)=丆{倁(&mut 专,上,丣,&mut
万);}}}倆.sort_by_key(|&(不,与)|(不,亞(乼,七,与)));let mut 俭=0usize;for&(_,与)in&倆{if 专.下(七)<俅{break;}let 且=云(&专);let Some(丹)=且.iter().map(|c|专.map().业(c,与)).min()else{break;};let
乛=(丮|专.丒(1-七)).世(侟);let 亅=偯(&专,乛,与,丹.saturating_add(之.侈));let 伟=亅[亅.len()-1];let 丁=且.iter().filter(|&c|专.map().业(c,与)==丹).max_by_key(|&c|{(伟[c],个(c,丮),std::cmp::Reverse(亞(乼,七,c)),)});let
Some(丁)=丁 else{break;};let(x,y)=個(丁);if 俳(&mut 专,L::乎{丅:1,x,y},&mut 万){丮.clear(丁);俭+=1;if 之.reserve{侟|=傔(&专,&亅,乛,丁,亅.len()-1,乼);}}}if 之.fill&&之.亃==仨::亙{while
俭<仆&&专.下(七)>=俅{let 丁=(云(&专)&丮).iter().max_by_key(|&c|{(个(c,丮),std::cmp::Reverse(丛[c]),std::cmp::Reverse(亞(乼,七,c)),)});let Some(丁)=丁 else{break;};let(x,y)=個(丁);if!俳(&mut
专,L::乎{丅:1,x,y},&mut 万){break;}丮.clear(丁);俭+=1;}}万}const 僬:F=15;const 儆:F=6;const 倾:F=10;const 儜:I=3;const 優:M=true;const 僱:F=0;const fn 侒(丂:C)->C{if 丂==0{1}else{Q-2}}const
fn 亞(仅:M,丂:C,丁:C)->C{if 仅&&丂==1{Q-1-丁}else{丁}}fn 储(仅:M,丂:C,且:G)->K<C>{let mut 万:K<C> =且.iter().collect();if 仅&&丂==1{万.reverse();}万}#[derive(Clone,Copy)]struct
中{open:F,侅:F,偝:I,俧:F,侑:F,傄:F,侠:I,停:F,偛:F,佾:F,伨:F,伸:F,乬:F,伬:F,仺:F,伣:F,仅:M,侒:F,}impl 中{const 仾:中=中{open:3,侅:2,偝:12,俧:4,侑:僬,傄:儆,侠:儜,停:2,偛:2,佾:0,伨:0,伸:0,乬:0,伬:0,仺:0,伣:0,仅:優,侒:僱,};const
fn 凯(self,伨:F,伸:F,乬:F)->中{中{伨,伸,乬,..self}}const fn 凮(self,伬:F,仺:F)->中{中{伬,仺,..self}}}fn 佬(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 乀(l:&J,上:G)->[I;Q]{let mut
乒=[I::MAX;Q];let 丵=l.map().valid;let mut 乘=上&丵;let mut 乐=乘;let mut d=0u8;while!乘.is_empty(){for 丁 in 乘.iter(){乒[丁]=d;}let 丆=(乘.丏()&丵).世(乐);乐|=丆;乘=丆;d=d.saturating_add(1);}乒}fn
兾(l:&J)->I{let 乒=乀(l,l.丒(0));l.丒(1).iter().map(|丁|乒[丁]).min().unwrap_or(I::MAX)}struct 仪<'a>{乏:&'a 中,七:C,theirs:[I;Q],伹:[I;Q],free:G,乆:G,ours:G,乇:G,丈:G,}impl
仪<'_>{fn new<'a>(l:&J,乏:&'a 中)->仪<'a>{let 七=l.両();let 乁=乀(l,l.丒(七));let 丛=乀(l,l.丒(1-七));let 伹=乀(l,G::丁(U[1-七]));let 丮=l.map().valid.世(l.丒(0)|l.丒(1));let
mut 乆=G::T;for 丁 in 丮.iter(){if 乁[丁]<=丛[丁]{乆.set(丁);}}仪{乏,七,theirs:丛,伹,free:丮,乆,ours:l.丒(七),乇:l.map().乇,丈:l.丈(七),}}fn value(&self,丁:C)->F{let 一=self;let
p=一.乏;let 个=F::from((G::丁(丁).丏()&一.free).count());let 京=p.偝;let 侅=F::from(京)-F::from(一.theirs[丁].min(京));let 仭=if p.俧>0{F::from(一.伹[丁].min(30))/p.俧}else{0};let
丘=F::from((G::丁(丁).丏()&一.ours).count());let line=if 丘<=1{p.伸}else{0};let 乬=if 一.乇.test(丁){p.乬}else{0};let 乬=if 丁==侒(一.七)&&一.乇.test(丁){乬+p.侒}else{乬};let
侤=if 个==0{p.伬}else{0};let 仺=p.仺*(22-F::from(一.伹[丁].min(22)));let 伣=p.伣*F::from((G::丁(丁).丏()&一.丈).count());p.open*个+p.侅*侅-仭+p.伨*丘-line+乬-侤+仺-伣}fn 丑(&self,且:G)->P<C>{let
乼=self.乏.仅;且.iter().max_by_key(|&丁|{(self.value(丁),std::cmp::Reverse(亞(乼,self.七,丁)),)})}fn 俘(&mut self,丁:C){let 一=self;一.free.clear(丁);一.乆.clear(丁);一.ours.set(丁);一.丈.set(丁);}}fn
佡(l:&mut J,丗:L,万:&mut Vec<L>)->M{let 今=l.乖(丗);if 今{万.push(丗);}今}fn 傮(l:&mut J,上:C,丣:C,万:&mut Vec<L>)->M{let Some((丌,_))=l.他(上)else{return false;};let(x,y)=佬(丣);佡(l,L::互{丌,x,y},万)}fn
凤(h:F,k:F)->F{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-倾}fn 冽(l:&J,乏:&中)->K<L>{侨(l,乏,乯::亙)}#[derive(Clone,Copy,PartialEq)]enum 乯{亙,付{乊:I,丈:I},}fn 侨(l:&J,乏:&中,亃:乯)->K<L>{let
mut 专=l.clone();let mut 丕=仪::new(l,乏);let mut 万=K::new();亿(&mut 专,&mut 丕,&mut 万);match 亃{乯::亙=>冴(&mut 专,&mut 丕,&mut 万),乯::付{乊,丈}=>{其(&mut 专,&mut 丕,乊,丈,&mut
万)}}万}fn 亿(l:&mut J,丕:&mut 仪<'_>,万:&mut Vec<L>){let 七=丕.七;let mut 仞:K<C> =K::new();loop{let 丳=l.义(七,1);let mut 伐:P<(O,C)> =None;for 上 in 储(丕.乏.仅,七,l.事()){if
仞.contains(&上){continue;}let 仁=(G::丁(上).丏()&丕.free&丳).count();if 仁==0{仞.push(上);}else if 伐.is_none_or(|(n,_)|仁<n){伐=Some((仁,上));}}let Some((_,上))=伐 else{break;};丕.丈.clear(上);match
丕.丑(G::丁(上).丏()&丕.free&丳){Some(丣)if 傮(l,上,丣,万)=>丕.俘(丣),_=>{丕.丈.set(上);仞.push(上);}}}for 上 in 仞{if!l.事().test(上){continue;}let 与=[丕.乆,丕.free].into_iter().find_map(|且|{且.iter().min_by_key(|&丁|{(l.map().业(上,丁),亞(丕.乏.仅,七,丁),)})});if
let Some(与)=与{傮(l,上,与,万);}}}fn 冴(l:&mut J,丕:&mut 仪<'_>,万:&mut Vec<L>){let 七=丕.七;let p=丕.乏;let h=(p.侑-F::from(l.乜())).max(p.傄);let 凜=(F::from(兾(l))-p.停).max(0)/p.偛.max(1)+p.佾;loop{let
下=l.下(七);let 丈=l.倉(七)as F;let 伔=F::from(丕.乆.count());let 丁=丕.丑(l.仱(七)&丕.free&l.义(七,1));let 僀=凤(h,(伔/(丈+1)).min(凜));let 偓=丁.is_some()&&下>=倾&&僀>0;let 傅=4*h-亷;let
乬=傆(l,丕);let 兘=乬.is_some()&&下>=亷&&傅>0;if 兘&&(!偓||傅>=僀){let(x,y)=佬(乬.unwrap_or_default());if 佡(l,L::仗{x,y},万){continue;}break;}let Some(丁)=丁.filter(|_|偓)else{break;};let(x,y)=佬(丁);if!佡(l,L::乎{丅:1,x,y},万){break;}丕.俘(丁);}}fn
傆(l:&J,丕:&仪<'_>)->P<C>{let 七=丕.七;(l.map().乇&l.丄(七)&l.伃()).iter().filter(|&乬|丕.theirs[乬]>丕.乏.侠).min_by_key(|&乬|{(l.map().业(U[七],乬),亞(丕.乏.仅,七,乬),)})}fn 其(l:&mut
J,丕:&mut 仪<'_>,乊:I,丈:I,万:&mut Vec<L>,){let 七=丕.七;for _ in 0..乊{let Some(乬)=傆(l,丕)else{break;};let(x,y)=佬(乬);if!佡(l,L::仗{x,y},万){break;}}for _ in 0..丈{let
Some(丁)=丕.丑(l.仱(七)&丕.free&l.义(七,1))else{break;};let(x,y)=佬(丁);if!佡(l,L::乎{丅:1,x,y},万){break;}丕.俘(丁);}}fn 乕(l:&J)->M{if l.两().is_some(){return false;}let
七=l.両();let 下=l.下(七);let 串=伙::new(l,七,true);l.丒(1-七).iter().any(|丁|串.不[丁]<=下)}#[derive(Clone,Copy)]struct 乍{乧:I,亃:乯,}const 倌:I=I::MAX;const 僒:[乯;8]=[乯::亙,乯::付{乊:0,丈:0},乯::付{乊:0,丈:1},乯::付{乊:0,丈:2},乯::付{乊:0,丈:倌,},乯::付{乊:1,丈:0},乯::付{乊:1,丈:1},乯::付{乊:1,丈:倌,},];struct
侳<'a>{主:&'a[中],仰:中,rest:乍,仝:P<乮>,之:Settings2,}impl 侳<'_>{fn 乏(&self,丞:乍)->&中{&self.主[C::from(丞.乧)%self.主.len()]}fn 三(&self,l:&J,丞:乍)->K<L>{侨(l,self.乏(丞),丞.亃)}}fn
先(l:&J,三:&[L],仰:&中)->(J,M){let mut 丆=l.clone();丆.供(三);if 丆.两().is_some()||乕(&丆){return(丆,true);}let 乥=冽(&丆,仰);丆.供(&乥);let 仢=丆.两().is_some()||乕(&丆)||丆.乜()>倕;(丆,仢)}fn
决(l:&J,丙:&[乍],企:&侳<'_>)->K<Z>{let 七=l.両();let mut 余=vec![佣(l,七)];let mut 亏=l.clone();for 丕 in 0..倕 as C{let 丞=丙.get(丕).copied().unwrap_or(企.rest);let 三=企.三(&亏,丞);let(丆,仢)=先(&亏,&三,&企.仰);if
仢{break;}亏=丆;余.push(佣(&亏,七));}余}fn 佣(l:&J,七:C)->Z{let mut hash:Z=0xcbf29ce484222325;let mut 修=|伽:Z|hash=(hash^伽).wrapping_mul(0x0100000001b3);for(凔,乗)in[l.丒(七),l.丈(七),l.乊()].into_iter().enumerate(){for
丁 in 乗.iter(){修(((凔 as Z)<<8)|丁 as Z);}修(0xff);}修(l.下(七)as Z);hash}enum 人{佇{临:C,争:C,乂:仦,侞:O,},佯(Settings1),}struct 五{仃:人,主:K<中>,仰:中,丙:K<乍>,侊:K<Z>,休:C,丬:O,仢:M,}impl
五{fn new(仃:人,主:K<中>,仰:中)->五{五{仃,主,仰,丙:K::new(),侊:K::new(),休:0,丬:0,仢:false,}}fn 冰(&mut self,l:&J)->M{let 一=self;let 凈=matches!(一.仃,人::佇{..}|人::佯(_));let
冲=!凈&&一.丬>0&&一.休>=一.侊.len();if!一.仢&&(冲||乕(l)){一.仢=true;}!一.仢}fn end(&mut self){self.仢=true;}fn 丕(&mut self,l:&J,仝:P<乮>)->K<L>{let 一=self;let 企=侳{主:&一.主,仰:一.仰,rest:乍{乧:0,亃:乯::亙,},仝,之:Settings2::DEFAULT,};if
let 人::佯(之)=一.仃{一.丬+=1;一.休+=1;return 丕(l,&之);}let 七=l.両();let 冥=一.侊.get(一.休)==Some(&佣(l,七));let 兵=matches!(一.仃,人::佇{侞,..}if 侞>0&&l.乜()>=侞);if!冥||兵{let
些=一.丬==0;一.丙=match 一.仃{人::佇{临,争,乂,..}=>{let 乂=&乂;let 乲=儕;let mut 么=丙(l,&一.主,乲,临,争,仝,乂,);么.resize(临,乲);么}人::佯(_)=>K::new(),};一.侊=match 一.仃{人::佇{..}=>凉(l,&一.主,&一.丙),_=>决(l,&一.丙,&企),};一.休=0;一.丬+=1;}let
丞=一.丙.get(一.休).copied().unwrap_or(企.rest);一.休+=1;企.三(l,丞)}}fn 凉(l:&J,主:&[中],丙:&[乍])->K<Z>{let 七=l.両();let mut 余=K::with_capacity(丙.len());let mut 亏=l.clone();for&丞
in 丙{if 亏.两().is_some(){break;}余.push(佣(&亏,七));亏=俈(&亏,&三(&亏,主,丞));}余}const 倕:O=20;const 儸:F=3;#[derive(Clone,Copy)]struct Settings2{临:F,}impl Settings2{const
DEFAULT:Settings2=Settings2{临:儸};}fn 么(l:&J,上:G)->[I;Q]{let 丵=l.map().valid;let mut 乒=[I::MAX;Q];let mut 乘=上&丵;let mut 乐=乘;let mut d=0u8;while!乘.is_empty(){for
丁 in 乘.iter(){乒[丁]=d;}let 丆=(乘.丏()&丵).世(乐);乐|=丆;乘=丆;d=d.saturating_add(1);}乒}fn 凨(l:&J,丂:C)->F{let 並=么(l,l.丄(丂));let 丛=么(l,l.丄(1-丂));l.map().valid.iter().map(|丁|match
並[丁].cmp(&丛[丁]){_ if 並[丁]==I::MAX=>0,std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}const 儞:[中;27]=主();const
儕:乍=乍{乧:16,亃:乯::亙,};const fn 主()->[中;27]{let 伨=[0,2,4];let 伸=[0,3,6];let 仺=[0,1,2];let mut 万=[中::仾;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let
伬=if g>0||t>0{4}else{0};万[i]=中::仾.凯(伨[g],伸[t],0).凮(伬,仺[w]);i+=1;}万}#[derive(Default)]struct 俁{且:F,丢:F,下:F,买:F,丷:F,佨:F,串:F,伖:F,}#[derive(Clone,Copy)]struct
仦{且:F,丢:F,下:F,丷:F,买:F,佨:F,串:F,伖:F,丶:F,伡:M,为:亢,}#[derive(Clone,Copy,PartialEq)]enum 亢{倧,倗(侴),侶{京:F},仼(仼),倔,}fn 凝(l:&J,丂:C)->[I;Q]{let 並=乀(l,G::丁(U[丂]));let
丛=乀(l,G::丁(U[1-丂]));let mut 仍=G::T;let mut 乆=G::T;for c in l.map().valid.iter(){if 並[c]==I::MAX||丛[c]==I::MAX{continue;}if 並[c]==丛[c]{仍.set(c);}if 並[c]<=丛[c]{乆.set(c);}}let
d=乀(l,仍);let mut 万=[I::MAX;Q];for c in 乆.iter(){万[c]=d[c];}万}fn 兑(l:&J,丂:C,仍:&[I;Q])->F{let d=乀(l,l.丄(丂));(0..Q).filter(|&c|仍[c]!=I::MAX&&d[c]!=I::MAX).map(|c|match
d[c].cmp(&仍[c]){std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仼{儏,}impl
仼{fn 伻(self,a:F,b:F,d:F)->F{let 仄=(a-b).abs()/2;match self{仼::儏=>a.min(d/2),}}}fn 兹(l:&J,丂:C,信:仼)->[F;Q]{let 並=乀(l,G::丁(U[丂]));let 丛=乀(l,G::丁(U[1-丂]));let
d=F::from(並[U[1-丂]]);let mut 万=[0;Q];for c in 0..Q{if 並[c]!=I::MAX&&丛[c]!=I::MAX{万[c]=信.伻(F::from(並[c]),F::from(丛[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侴{儫(F),}impl 侴{fn 伻(self,仄:F)->F{match self{侴::儫(亨)=>(亨-仄).max(0).pow(2),}}}type 佶=[F;4];fn 凃(l:&J,丂:C)->[F;Q]{struct 佀{丄:G,亖:[佮;Q],乴:[佮;Q],size:[F;Q],丷:[F;Q],仹:佮,}fn
伕(d:&mut 佀,v:C){d.仹+=1;d.亖[v]=d.仹;d.乴[v]=d.仹;d.size[v]=1;for w in(G::丁(v).丏()&d.丄).iter(){if d.亖[w]==0{伕(d,w);d.size[v]+=d.size[w];d.乴[v]=d.乴[v].min(d.乴[w]);if
d.乴[w]>=d.亖[v]{d.丷[v]+=d.size[w];}}else{d.乴[v]=d.乴[v].min(d.亖[w]);}}}let mut d=佀{丄:l.丄(丂),亖:[0;Q],乴:[0;Q],size:[0;Q],丷:[0;Q],仹:0,};let 乵=U[丂];if d.丄.test(乵){伕(&mut
d,乵);}d.丷[乵]=0;d.丷}fn 凅(l:&J,丂:C)->俁{let 丄=l.丄(丂);let 丷=凃(l,丂);let 伹=乀(l,G::丁(U[1-丂]));let mut 万=俁{且:F::from(丄.count()),丢:l.丢(丂),下:l.下(丂),串:F::MAX,伖:凨(l,丂)/2,..俁::default()};for
丁 in 丄.iter(){if 丷[丁]>0{万.买+=1;万.丷=万.丷.max(丷[丁]);}if 丁!=U[丂]&&(G::丁(丁).丏()&丄).count()<=1{万.佨+=1;}万.串=万.串.min(F::from(伹[丁]));}万}fn 凧(l:&J,丂:C,乂:&仦,作:G)->F{let
伉=F::from((l.丒(丂)&作).count());let s=凅(l,丂);let o=乂;o.且*s.且+o.丢*s.丢+o.下*s.下-o.丷*s.丷-o.买*s.买-o.佨*s.佨-o.串*s.串.min(30)+o.伖*s.伖+o.丶*伉}fn 伍(l:&J)->G{仿::of(l).伍()}fn
写(l:&J)->G{let 並=乀(l,G::丁(U[0]));let 丛=乀(l,G::丁(U[1]));let mut 丼=G::T;for c in l.map().valid.iter(){if 並[c]!=I::MAX&&丛[c]!=I::MAX&&並[c].abs_diff(丛[c])<=2{丼.set(c);}}丼}fn
伓(l:&J)->[F;Q]{let a=乀(l,G::丁(U[0]));let b=乀(l,G::丁(U[1]));let mut 万=[F::MAX;Q];for c in 0..Q{if a[c]!=I::MAX&&b[c]!=I::MAX{万[c]=F::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伞{丶:G,丼:G,乧:[F;Q],伓:[F;Q],乘:G,front:[I;Q],}impl 伞{fn of(l:&J,乂:&仦)->伞{let 傀=matches!(乂.为,亢::倧);let mut 乧=[0;Q];if let 亢::倗(兤)=乂.为{for(w,仄)in 乧.iter_mut().zip(伓(l)){*w=if
仄==F::MAX{0}else{兤.伻(仄)};}}if let 亢::仼(信)=乂.为{乧=兹(l,l.両(),信);}let(冻,乘)=match 乂.为{亢::侶{..}=>{let r=伓(l);let mut f=G::T;for(c,&仄)in r.iter().enumerate(){if
仄==0{f.set(c);}}(r,f)}_=>([F::MAX;Q],G::T),};伞{乧,伓:冻,乘,front:if 乂.为==亢::倔{凝(l,l.両())}else{[I::MAX;Q]},丶:if 乂.丶!=0||傀{仿::of(l).伍()}else{G::T},丼:if 傀{写(l)}else{G::T},}}}fn
伭(l:&J,丂:C,乂:&仦,乑:伞)->佶{let 伷=凧(l,丂,乂,乑.丶);match 乂.为{亢::倗(_)|亢::仼(_)=>{let 丄=l.丄(丂);let 凫:F=丄.iter().map(|c|乑.乧[c]).sum();[F::from(丄.count()),凫,伷,0]}亢::侶{京}=>{let
丄=l.丄(丂);let d=乀(l,丄);let 伅:F=乑.乘.iter().map(|c|F::from(d[c]).min(京)).sum();[F::from(丄.count()),-伅,伷,0]}亢::倔=>[F::from(l.丄(丂).count()),兑(l,丂,&乑.front),伷,0,],亢::倧=>{let
丒=l.丒(丂);let 丶=F::from((丒&乑.丶).count());let 丼=F::from((丒&乑.丼).count());match 乂.为{_=>[F::from(l.丄(丂).count()),丶,丼,伷],}}}}fn 俈(l:&J,三:&[L])->J{let mut 丆=l.clone();丆.供(三);if
丆.两().is_none(){丆.供(&[]);}丆}const 倍:I=I::MAX;fn 三(l:&J,主:&[中],丞:乍)->K<L>{if 丞.乧==倍{let 之=Settings1{乏:主.first().copied().unwrap_or(中::仾),亃:if 丞.亃==乯::亙{仨::亙}else{仨::倎},..Settings1::DEFAULT};return
丕(l,&之);}侨(l,&主[C::from(丞.乧)%主.len()],丞.亃,)}fn 傗(l:&J,主:&[中],丙:&[乍],乲:乍,临:C,)->J{let mut 亏=l.clone();for 丕 in 0..临{if 亏.两().is_some(){break;}let 丞=丙.get(丕).copied().unwrap_or(乲);亏=俈(&亏,&三(&亏,主,丞));}亏}fn
凎(l:&J,主:&[中],伡:M)->K<(乍,K<L>)>{let mut 万:K<(乍,K<L>)> =K::new();if 伡{for 亃 in[乯::亙,乯::付{乊:0,丈:I::MAX,},]{let 丞=乍{乧:倍,亃,};let c=三(l,主,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}for
乧 in 0..主.len().min(C::from(I::MAX)){for&亃 in&僒{let 丞=乍{乧:乧 as I,亃,};let c=三(l,主,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}万}fn 兏(l:&J,主:&[中],乲:乍,临:C,争:C,仝:P<乮>,乂:&仦,)->K<乍>{let
七=l.両();let 你=||仝.is_some_and(|t|乮::now()>=t);let 乑=伞::of(l,乂);let 仓=|丙:&[乍]|伭(&傗(l,主,丙,乲,临),七,乂,乑);let mut 丑:(佶,K<乍>)=(仓(&[]),K::new());let mut 乘:K<(J,K<乍>)>
=vec![(l.clone(),K::new())];for 亮 in 0..临{let mut 仜:K<(佶,J,K<乍>)> =K::new();let mut 乐:HashMap<Z,C> =HashMap::new();for(傉,丙)in&乘{if 你(){break;}for(丞,c)in
凎(傉,主,乂.伡){let 丆=俈(傉,&c);let mut 俕=丙.clone();俕.push(丞);let v=伭(&丆,七,乂,乑);let 伭=佣(&丆,七);match 乐.get(&伭){Some(&丩)if 仜[丩].0>=v=>{}Some(&丩)=>仜[丩]=(v,丆,俕),None=>{乐.insert(伭,仜.len());仜.push((v,丆,俕));}}}}if
仜.is_empty(){break;}仜.sort_by(|a,b|b.0 .cmp(&a.0));仜.truncate(争);let 亊=亮+1==临||你();for(i,(_,_,丙))in 仜.iter().take(if 亊{争}else{1}).enumerate(){if i>0&&你(){break;}let
v=仓(丙);if v>丑.0{丑=(v,丙.clone());}}if 亊{break;}乘=仜.into_iter().map(|(_,s,p)|(s,p)).collect();}丑.1}fn 丙(l:&J,主:&[中],乲:乍,临:C,冘:C,仝:P<乮>,乂:&仦,)->K<乍>{let 七=l.両();let
乑=伞::of(l,乂);let 仓=|丙:&[乍]|伭(&傗(l,主,丙,乲,临),七,乂,乑);let mut 丑:(佶,K<乍>)=(仓(&[]),K::new());let mut 争=2;loop{let 乢=兏(l,主,乲,临,争,仝,乂);let v=仓(&乢);if v>丑.0{丑=(v,乢);}let
你=仝.is_some_and(|t|乮::now()>=t);if 你||(仝.is_none()&&争>=冘){break;}争*=2;}丑.1}const 僫:C=4+12;fn 临(俨:impl BufRead,mut 侘:impl Write,mut 俊:impl FnMut(&str,&str,O,乮)->九,)->Result<(),九>{let
mut 乙=倨{傜:俨};let Some(些)=乙.line()?else{return Ok(());};let mut 伫=format!("{}\n",些);乙.take(丝(&些,"mine spot count")?,&mut 伫)?;let mut 丕=0;loop{let Some(些)=乙.line()?else{return
Ok(());};let 乌=乮::now();丕+=1;let mut 亶=format!("{}\n",些);乙.take(僫-1,&mut 亶)?;for 乸 in["building count","unit count"]{let line=乙.傞()?;let n=丝(&line,乸)?;亶.push_str(&line);亶.push('\n');乙.take(n,&mut
亶)?;}let 俊=俊(&伫,&亶,丕,乌);writeln!(侘,"{}",俊).and_then(|()|侘.flush()).map_err(|伄|format!("turn {}: cannot write the answer: {}",丕,伄))?;}}struct 倨<R>{傜:R,}impl<R:BufRead>倨<R>{fn
line(&mut self)->Result<P<九>,九>{let mut line=九::new();match self.傜.read_line(&mut line){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(line.trim_end_matches(['\r','\n']).to_string())),Err(伄)=>Err(format!("cannot read input: {}",伄)),}}fn
傞(&mut self)->Result<九,九>{self.line()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:C,亶:&mut String)->Result<(),九>{for
_ in 0..n{亶.push_str(&self.傞()?);亶.push('\n');}Ok(())}}fn 丝(line:&str,乸:&str)->Result<C,九>{match line.trim().parse::<C>(){Ok(n)if n<=僼=>Ok(n),_=>Err(format!("bad {} {line:?}",乸)),}}const
僼:C=144;const 儳:F=3;const 僳:F=2;const 儀:C=16;fn 冮(l:&J,万:&mut Vec<L>){let 丂=l.両();let mut 仃=倰{s:l.clone(),丂,丱:1-丂,与:U[1-丂],侐:U[丂],丕:l.乜(),万,};仃.run();}struct
倰<'a>{s:J,丂:C,丱:C,与:C,侐:C,丕:O,万:&'a mut Vec<L>,}fn 侬(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俯(丌:O,丁:C)->L{let(x,y)=侬(丁);L::互{丌,x,y}}fn 傼(丅:I,丁:C)->L{let(x,y)=侬(丁);L::乎{丅,x,y}}impl
倰<'_>{fn run(&mut self){let 一=self;if 一.佛(){return;}一.亿();if 一.佛(){return;}一.亣();一.仆();}fn 乒(&self,上:C,丣:C)->F{F::from(self.s.map().业(上,丣))}fn 乖(&mut self,丗:L)->M{let
亄=self.s.乖(丗);if 亄{self.万.push(丗);}亄}fn 似(&self,乃:&J)->M{乃.两()==Some(亓::亻(self.丂))}fn 佛(&mut self)->M{let 一=self;if 一.s.两().is_some(){return false;}for
丁 in 一.s.事().iter(){if 一.乒(丁,一.与)!=1{continue;}let Some((丌,_))=一.s.他(丁)else{continue;};let 丗=俯(丌,一.与);let mut 乃=一.s.clone();if 乃.乖(丗)&&一.似(&乃){return 一.乖(丗);}}let
Some(严)=一.党()else{return false;};let mut 乃=一.s.clone();if!严.iter().all(|&丗|乃.乖(丗))||!一.似(&乃){return false;}for 丗 in 严{一.乖(丗);}true}fn 党(&self)->P<K<L>>{let
一=self;const 倛:F=F::MAX;let 亳=一.s.乄().亾();let 丳:K<G> =(1..=亳).map(|丅|一.s.义(一.丂,丅)).collect();let 佖=|丁:C|{丳.iter().position(|乗|乗.test(丁)).map(|丐|(丐 as I+1,10*(丐
as F+1)))};let 丄=一.s.丄(一.丂);let mut 不=[倛;Q];let mut 习=[C::MAX;Q];let mut 亄=[false;Q];for 丁 in 丄.iter(){不[丁]=0;}loop{let mut 丆:P<C> =None;for 丁 in 0..Q{if!亄[丁]&&不[丁]<倛&&丆.is_none_or(|n|不[丁]<不[n]){丆=Some(丁);}}let
Some(丁)=丆 else{break;};if 不[丁]>一.s.下(一.丂){break;}亄[丁]=true;if 丁==一.与{break;}for&乹 in&一.s.map().丏[0][丁]{if 乹==亹{break;}let 乹=C::from(乹);if 亄[乹]||丄.test(乹){continue;}let
Some((_,仴))=佖(乹)else{continue;};if 不[丁]+仴<不[乹]{不[乹]=不[丁]+仴;习[乹]=丁;}}}if 不[一.与]>一.s.下(一.丂){return None;}let mut 严=K::new();let mut 丁=一.与;while!丄.test(丁){let(丅,_)=佖(丁)?;严.push(傼(丅,丁));丁=习[丁];}严.reverse();Some(严)}fn
乛(&self,乚:&J)->F{let(七,仸)=(self.丂,self.丱);let 习=&self.s;let 丝=|乗:G|F::from(乗.count());let 丘=丝(乚.丒(七))-丝(习.丒(七));let 仕=丝(习.丒(仸))-丝(乚.丒(仸));let 俬=丝(习.丄(仸))-丝(乚.丄(仸));let
侓=习.估(仸)-乚.估(仸);let 乊=丝(习.乊()&习.丒(仸))-丝(乚.乊()&乚.丒(仸));12*丘+20*仕+8*(俬-仕).max(0)+5*侓+25*乊}fn 傪(&self,丁:C)->F{let 一=self;let 乬=一.s.map().乇.test(丁);if 乬&&一.s.乄().侀()&&!一.s.丒(一.丂).test(丁){20}else{0}}fn
偧(&self,丠:F)->M{let 一=self;一.s.丈(一.丱).iter().any(|丁|一.乒(丁,一.侐)<=丠)}fn 亿(&mut self){let 一=self;let mut 丈:K<(F,C)> =一.s.事().iter().map(|丁|(一.乒(丁,一.与),丁)).collect();丈.sort_unstable();for(亱,丁)in
丈{if 一.s.两().is_some(){return;}let Some((丌,丅))=一.s.他(丁)else{continue;};let 丳=一.s.义(一.丂,丅);let 乹=一.s.map().丏[一.丂][丁];let mut 丑:P<(F,C)> =None;for&丆 in 乹.iter().take_while(|&&丆|丆!=亹){let
丆=C::from(丆);if!丳.test(丆){continue;}let mut 乃=一.s.clone();if!乃.乖(俯(丌,丆)){continue;}let 丫=if 一.似(&乃){100000}else{一.乛(&乃)+10*(亱-一.乒(丆,一.与))+一.傪(丆)};if 丑.is_none_or(|(亨,_)|丫>亨){丑=Some((丫,丆));}}if
let Some((丫,丆))=丑{if 丫>0{一.乖(俯(丌,丆));}}}}fn 亣(&mut self){let 一=self;if 一.s.两().is_some(){return;}if 一.偧(儳){一.凟();}else{一.乊();}}fn 凟(&mut self){let 一=self;if!一.s.乄().传()||一.s.下(一.丂)<亷{return;}let
乹=一.s.map().丏[一.丂][一.侐];let 且:K<C> =乹.iter().take_while(|&&丁|丁!=亹).map(|&丁|C::from(丁)).collect();let 乁=一.s.丒(一.丂);if 且.iter().any(|&丁|乁.test(丁)&&一.s.书().test(丁)){return;}for
丁 in 且{let(x,y)=侬(丁);if 一.乖(L::亡{x,y}){return;}}}fn 乊(&mut self){let 一=self;if!一.s.乄().侀(){return;}while 一.s.下(一.丂)>=亷{let 丮=一.s.map().乇&一.s.丒(一.丂)&一.s.丄(一.丂)&一.s.伃();let
Some(丁)=丮.iter().min_by_key(|&丁|(一.乒(丁,一.侐),丁))else{return;};let(x,y)=侬(丁);if!一.乖(L::仗{x,y}){return;}}}fn 仆(&mut self){let 一=self;let 傟=if 一.丕<=3{0}else{5};for
_ in 0..儀{if 一.s.两().is_some(){return;}let 下=一.s.下(一.丂);if 下<10{return;}let 冉=一.偧(僳);let 丹=一.s.仱(一.丂);let mut 丑:P<(F,L)> =None;let mut 俾:P<(F,L)> =None;let
mut 偌=G::T;for 丅 in 1..=一.s.乄().亾(){let 丳=一.s.义(一.丂,丅);let 仁=(丹&丳).世(偌);偌=丳;let 仴=10*F::from(丅);if 仴>下{continue;}for 丁 in 仁.iter(){let 丗=傼(丅,丁);let mut
乃=一.s.clone();if!乃.乖(丗){continue;}let 乱=乃.下(一.丂);let 丢=乃.丢(一.丂);let 侓=一.s.估(一.丱)-乃.估(一.丱);let 光=if 侓>0&&冉{乱+丢>=0}else{丢>=0&&(乱>=傟||侓>0)};if!光{continue;}let
乛=一.乛(&乃);let 丫=乛+一.傪(丁)-6*一.乒(丁,一.与)-10*(F::from(丅)-1);if 乛>0{if 丑.is_none_or(|(亨,_)|丫>亨){丑=Some((丫,丗));}}else if 丢>=3&&乱>=傟+10&&丅==1{if 俾.is_none_or(|(亨,_)|丫>亨){俾=Some((丫,丗));}}}}let
Some((_,丗))=丑.or(俾)else{return;};if!一.乖(丗){return;}}}}fn 冁(l:&J,万:&mut Vec<L>){万.clear();冮(l,万);}const 亁:F=F::MAX;const 僿:C=8;struct 伙{不:[F;Q],习:[I;Q],}fn
佐(l:&J,丂:C,亿:M,与:C)->F{偞(l,丂,亴(l,丂,亿),与)}fn 偞(l:&J,丂:C,亴:G,与:C)->F{let mut 不=亁;例(l,丂,亴,|丞,new|{if new.test(与){不=10*丞 as F;}不!=亁});不}fn 偟(l:&J,丂:C,亴:G,与:C,丠:F,)->F{let
mut 不=亁;例(l,丂,亴,|丞,new|{if 10*丞 as F>丠{return true;}if new.test(与){不=10*丞 as F;}不!=亁});不}fn 冶(l:&J,丂:C,亴:G,丿:F,与:C,丠:F,)->(G,F){let mut 乕=G::T;let mut
不=亁;例(l,丂,亴,|丞,new|{let 丩=10*丞 as F;if 丩>丿&&(丩>丠||不!=亁){return true;}if 丩<=丿{乕|=new;}if 丩<=丠&&不==亁&&new.test(与){不=丩;}不!=亁&&丩+10>丿});(乕.世(l.丄(丂)),不)}fn
兠(l:&J,丂:C,亿:M,与:C,丠:F,)->F{偟(l,丂,亴(l,丂,亿),与,丠)}fn 冷(l:&J,丂:C,亴:G,丿:F)->G{let mut 乕=G::T;例(l,丂,亴,|丞,new|{if 10*丞 as F>丿{return true;}乕|=new;false});乕.世(l.丄(丂))}fn
亴(l:&J,丂:C,亿:M)->G{if 亿&&丂==l.両(){l.事()}else{G::T}}fn 例(l:&J,丂:C,亴:G,mut 伕:impl FnMut(C,G)->M,){let 亳=l.乄().亾();let mut 佖=[G::T;3];let mut 义=[G::T;3];let
mut 乐=G::T;for 丅 in 1..=亳{let 乗=l.义(丂,丅);义[C::from(丅)-1]=乗;佖[C::from(丅)-1]=乗.世(乐);乐|=乗;}let mut 个=[l.丄(丂),G::T,G::T,G::T];let 冝=亴&l.丈(丂);for 丅 in 1..=亳{let
凚=冝&l.伺(丅);个[0]|=凚.丏()&义[C::from(丅)-1];}let mut 亄=G::T;for 丞 in 0..{let new=个[丞%4].世(亄);个[丞%4]=G::T;if 伕(丞,new){return;}亄|=new;let 丆=new.丏().世(亄);for(伟,且)in
佖.iter().enumerate(){个[(丞+伟+1)%4]|=丆&*且;}if 个.iter().all(|乗|乗.世(亄).is_empty()){break;}}}impl 伙{fn new(l:&J,丂:C,亿:M)->伙{let 亳=C::from(l.乄().亾());let mut
丳=[G::T;3];for(丐,乗)in 丳.iter_mut().enumerate().take(亳){*乗=l.义(丂,丐 as I+1);}let 丄=l.丄(丂);let 丏=&l.map().丏[0];let mut 不=[亁;Q];let mut 习=[亹;Q];let mut 个=[0u8;Q];let
mut 丝=0;let mut 傤=G::T;for 丁 in 丄.iter(){不[丁]=0;个[丝]=丁 as I;丝+=1;}if 亿&&丂==l.両(){for 上 in l.事().iter(){let Some(丅)=l.佪(上)else{continue;};let 么=G::丁(上).丏()&丳[C::from(丅)-1];for
丁 in 么.iter(){if 不[丁]!=0{不[丁]=0;个[丝]=丁 as I;丝+=1;}}}}while 丝>0{let mut 丑=0;for 丐 in 1..丝{let(a,b)=(C::from(个[丐]),C::from(个[丑]));if(不[a],a)<(不[b],b){丑=丐;}}let
丁=C::from(个[丑]);丝-=1;个[丑]=个[丝];傤.set(丁);for&丆 in&丏[丁]{if 丆==亹{break;}let 丆=C::from(丆);if 傤.test(丆)||丄.test(丆){continue;}let Some(丅)=丳[..亳].iter().position(|乗|乗.test(丆))else{continue;};let
傻=不[丁]+10*(丅 as F+1);if 傻<不[丆]{if 不[丆]==亁{个[丝]=丆 as I;丝+=1;}不[丆]=傻;习[丆]=丁 as I;}}}伙{不,习}}fn path(&self,与:C)->K<C>{let mut path=K::new();if 与>=Q||self.不[与]==亁{return
path;}let mut 丁=与;while self.习[丁]!=亹{path.push(丁);丁=C::from(self.习[丁]);}path.reverse();path}}struct 佲{三:K<L>,不:F,}fn 冗(l:&J,丂:C,丁:C)->P<I>{(1..=l.乄().亾()).find(|&丅|l.义(丂,丅).test(丁))}fn
冺(专:&mut J,七:C,丟:C,丿:F,三:&mut Vec<L>,亵:&mut i64,)->M{loop{if 专.两()==Some(亓::亻(七)){return true;}if 专.丒(七).test(丟)&&专.丄(七).test(丟){return true;}let 串=伙::new(专,七,false);let
不=串.不[丟];if 不==亁||*亵+不>丿{return false;}let Some(&丁)=串.path(丟).first()else{return false;};let Some(丅)=冗(专,七,丁)else{return false;};let 丗=L::乎{丅,x:(丁%Y)as
I,y:(丁/Y)as I,};if!专.乖(丗){return false;}*亵+=10*F::from(丅);三.push(丗);}}fn 偉(l:&J,七:C,交:&[C],丿:F)->P<佲>{let mut 专=l.clone();let mut 三=K::new();let mut 亵=0;for&丟
in 交{if!冺(&mut 专,七,丟,丿,&mut 三,&mut 亵){return None;}}(亵<=丿).then_some(佲{三,不:亵,})}fn 凡(l:&J,七:C,与:C)->F{let 丵=l.map().valid;let 丒=l.丒(七)&丵;let 偗=|mut 丽:G|loop{let
丆=丽|(丽.丏()&丒);if 丆==丽{return 丽;}丽=丆;};let mut 丽=偗(l.丄(七));let mut 么=0;while!丽.test(与){let new=丽.丏().世(丽)&丵;if new.is_empty(){return F::MAX/20;}丽=偗(丽|new);么+=1;}么}fn
俓(l:&J,与:C,丿:F)->P<佲>{if 丿<0||l.两().is_some()||与>=Q||l.map().乾.test(与){return None;}let 七=l.両();if l.丒(七).test(与)&&l.丄(七).test(与){return Some(佲{三:K::new(),不:0,});}if
10*凡(l,七,与)>丿{return None;}let mut 丑=偉(l,七,&[与],丿);let 些=伙::new(l,七,false);let mut 书:K<C> =(l.书()&l.丒(1-七)).iter().filter(|&乷|乷!=与&&些.不[乷]!=亁).collect();书.sort_by_key(|&乷|(l.map().业(乷,与),乷));书.truncate(僿);for
乷 in 书{if let Some(严)=偉(l,七,&[乷,与],丿){if 丑.as_ref().is_none_or(|亨|严.不<亨.不){丑=Some(严);}}}丑}const 僾:C=20000;struct 佴{三:K<L>,不:F,且:F,丈:F,亣:F,丢:F,丨:F,}struct
侺{且:F,丈:F,亣:F,}fn 偶(l:&J,丂:C)->侺{let 丄=l.丄(丂);let 丈=l.丈(丂)&丄;let 丫=倈(l,丈);侺{且:F::from(丄.count()),丈:丫,亣:F::from(((l.乊()|l.书())&丄).count()),}}struct 倴{七:C,伾:G,习:侺,丢:F,伯:C,丿:F,伲:C,path:K<L>,乢:K<佴>,index:HashMap<佃,C,BuildHasherDefault<DefaultHasher>>,}type
佃=[Z;3];fn 凭(mut 乪:佃,丁:C)->佃{乪[丁/64]|=1<<(丁%64);乪}impl 倴{fn 偢(&mut self,专:&J,亊:P<C>,仕:佃,不:F,)->M{let 一=self;let 七=一.七;let 仁=match 亊{None=>专.仱(七),Some(丁)=>G::丁(丁).丏(),}&一.伾;let
仁=仁.世(专.丒(七));let mut 丳=[G::T;3];for 丅 in 1..=专.乄().亾(){丳[C::from(丅)-1]=专.义(七,丅);}for 丁 in 仁.iter(){let 亳=C::from(专.乄().亾());let Some(丐)=丳[..亳].iter().position(|乗|乗.test(丁))else{continue;};let
丅=丐 as I+1;let 仴=10*F::from(丅);if 不+仴>一.丿{continue;}if 一.伲>=僾{return false;}一.伲+=1;let mut 丆=专.clone();let 丗=L::乎{丅,x:(丁%Y)as I,y:(丁/Y)as I,};if!丆.乖(丗){continue;}一.path.push(丗);let
伶=凭(仕,丁);一.冸(&丆,伶,不+仴);let 兦=一.path.len()<一.伯&&丆.两().is_none();let 兿=!兦||一.偢(&丆,Some(丁),伶,不+仴);一.path.pop();if!兿{return false;}}true}fn 冸(&mut self,乚:&J,伶:佃,不:F){let
一=self;let 佟=1-一.七;let 二=偶(乚,佟);let 且=一.习.且-二.且;let 丈=一.习.丈-二.丈;if 且<=0&&丈<=0{return;}let 亣=一.习.亣-二.亣;let 丢=乚.丢(一.七)-一.丢;let 凰=乚.两()==Some(亓::亻(一.七));let
丨=if 凰{F::MAX/2}else{3*且+丈+10*亣+2*丢-不};if let Some(&丩)=一.index.get(&伶){if 不>=一.乢[丩].不{return;}}let 丷=佴{三:一.path.clone(),不,且,丈,亣,丢,丨,};match 一.index.get(&伶){Some(&丩)=>一.乢[丩]=丷,None=>{一.index.insert(伶,一.乢.len());一.乢.push(丷);}}}}fn
偠(l:&J,伯:C,丿:F,丠:C)->K<佴>{久(l,伯,丿,丠).0}fn 久(l:&J,伯:C,丿:F,丠:C)->(K<佴>,C){if l.两().is_some()||伯==0||丠==0{return(K::new(),0);}let 七=l.両();let 佟=1-七;let mut
俹=倴{七,伾:l.丒(佟)|l.丒(佟).丏(),习:偶(l,佟),丢:l.丢(七),伯,丿,伲:0,path:K::new(),乢:K::new(),index:HashMap::default(),};俹.偢(l,None,[0;3],0);let 伲=俹.伲;let mut 乢=俹.乢;乢.sort_by(|a,b|b.丨.cmp(&a.丨).then(a.不.cmp(&b.不)));乢.truncate(丠);(乢,伲)}const
伝:F=1000000;const 侼:F=200;fn 俺(l:&J,丂:C)->[F;5]{let 丄=l.丄(丂);let 丈=倈(l,l.丈(丂)&丄);[l.下(丂),3*l.丢(丂),4*F::from(丄.count()),丈,10*F::from((l.书()&丄).count()),]}fn
倈(l:&J,且:G)->F{(1..=3u8).map(|丅|{10*F::from(丅)*F::from((且&l.伺(丅)).count())}).sum()}fn 乆(l:&J,丂:C)->F{俺(l,丂).iter().sum()}fn 傃(l:&J,丂:C,乻:G)->F{let 丠=l.下(丂)+l.丢(丂)+侼;偬(l,丂,偟(l,丂,乻,U[1-丂],丠),)}fn
傂(l:&J,丂:C,乻:G)->(F,G){let 丿=l.下(丂)+l.丢(丂);let(串,不)=冶(l,丂,乻,丿,U[1-丂],丿+侼,);(偬(l,丂,不),串)}fn 偬(l:&J,丂:C,不:F)->F{if 不==亁{return F::MIN;}l.下(丂)+l.丢(丂)-不}fn
侜(亲:F)->F{亲.clamp(-侼,0)}fn 兴(l:&J,丂:C,乻:[G;2],)->(F,[F;2]){let 丧=1-丂;偨(l,丂,||{[傃(l,丂,乻[0]),傃(l,丧,乻[1]),]})}fn 偨(l:&J,丂:C,仐:impl FnOnce()->[F;2],)->(F,[F;2]){let
丧=1-丂;match l.两(){Some(亓::亻(凬))=>{return(if 凬==丂{伝}else{-伝},[0,0])}Some(亓::候)=>return(0,[0,0]),None=>{}}let mut 丨=乆(l,丂)-乆(l,丧);if 丂==l.両(){let mut 丆=l.clone();丆.伦();if
丆.两().is_none()&&兠(&丆,丧,true,U[丂],丆.下(丧))!=亁{丨-=伝/2;}}let 仐=仐();(丨+侜(仐[0])-侜(仐[1]),仐)}
