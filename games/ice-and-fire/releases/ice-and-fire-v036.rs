// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type C=usize;type I=u8;type 佪=u16;type M=u32;type Z=u64;type 伽=u128;type 佩=i32;type F=i64;type 亅=f64;type O=bool;type 乙=String;type 乫=Instant;type K<T>=Vec<T>;type
P<T>=Option<T>;use std::cell::RefCell;use std::collections::{BTreeMap,BTreeSet,HashMap};use std::collections::hash_map::DefaultHasher;use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::{Arc,OnceLock};use std::time::{Duration,Instant};const
僝:O=true;fn 共(l:&J,丁:C,佤:F,丰:G,丢:F)->O{let 七=l.両();let 丮=1-七;let 偪=僝&&丢<=l.下(丮)+2*l.丣(丮).max(0);let 似=G::丁(丁)|G::丁(丁).不();if!偪&&(似&丰).is_empty(){return
false;}let(x,y)=乪(丁);let mut 乕=l.clone();if!乕.乑(L::亝{x,y}){return false;}if 佣(&乕,七)<佤{return true;}偪&&传(&乕,丮,false,U[七])>丢}const 儱:O=false;const 僽:I=2;const
倪:I=1;const 們:I=2;const 併:C=0;const 侵:C=2;const 儆:O=false;const 儈:O=false;const 儇:O=false;const 儅:O=false;const 僧:C=4;const 倍:C=5;#[derive(Clone)]enum
中{仠(L),亴(K<L>),}impl 中{fn 三(&self)->&[L]{match self{中::仠(世)=>std::slice::from_ref(世),中::亴(三)=>三,}}}fn 乪(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 偢(l:&J,万:&mut
Vec<中>){万.clear();if l.两().is_some(){return;}let 七=l.両();let 亯=l.义().人();let mut 丯=[G::T;4];for 丆 in 1..=亯{丯[C::from(丆)]=l.乍(七,丆);}for 上 in l.予().iter(){let
Some((丌,丆))=l.仏(上)else{continue;};let 乂=G::丁(上).不()&丯[C::from(丆)];for 丠 in 乂.iter(){let(x,y)=乪(丠);万.push(中::仠(L::亏{丌,x,y}));}}let 下=l.下(七);let 丄=l.丄(七);let
丸=l.们(七);let 于=match 僽{0=>丸,1=>{let 佌=l.map().valid.丕(丄).不()&丄;丸.丕(丄)|佌}_=>丸.丕(丄),};for 丆 in 1..=亯{let 专=10*F::from(丆);if 下<专{break;}let mut 且=于&丯[C::from(丆)];for
冄 in 1..丆{且=且.丕(丯[C::from(冄)]);}for 丁 in 且.iter(){let(x,y)=乪(丁);万.push(中::仠(L::么{丆,x,y}));}}if 下>=亳{let 丫=l.丐(七)&丸&l.仾();if l.义().佻(){for 丁 in(丫&l.map().久).iter(){let(x,y)=乪(丁);万.push(中::仠(L::仐{x,y}));}}if
l.义().伝(){let 佌=l.map().valid.丕(l.丐(七)).不();let 且=(丫&佌).丕(l.map().久);let 丰=丰(l,1-七);let 佤=F::from((丰&l.丄(七)).count());let 丢=传(l,1-七,false,U[七]);let 丨=if
儱{let(仈,侉)=乒(l,七);仈.丕(侉)}else{G::T};for 丁 in 且.iter().filter(|&丁|{let 似=G::丁(丁)|G::丁(丁).不();!(似&丨).is_empty()||共(l,丁,佤,丰,丢)}){let(x,y)=乪(丁);万.push(中::仠(L::亝{x,y}));}}}let
兰=match 倪{1=>亳,2=>10,_=>F::MAX,};if 下>=兰{let 丰=丰(l,1-七);let 亻=l.map().valid.丕(l.丐(七)|l.丐(1-七));for 上 in(l.予()&丰).iter(){let Some((丌,丆))=l.仏(上)else{continue;};let
乂=G::丁(上).不()&丯[C::from(丆)]&亻;let(伃,伄)=乪(上);let 仉=if 倪==1{if l.map().久.test(上){continue;}L::亝{x:伃,y:伄}}else{L::么{丆:1,x:伃,y:伄,}};for 丠 in 乂.iter(){let(x,y)=乪(丠);万.push(中::亴(vec![L::亏{丌,x,y},仉]));}}}if
們!=0&&下>=亳&&l.义().伝(){兤(l,&丯,万);}if 併!=0&&下>=20{冩(l,丯[1],下,万);}if 儅{兔(l,丯[1],下,万);}for 丶 in 偔(l,倍,下,僧){if 丶.三.len()>1{万.push(中::亴(丶.三));}}if let Some(丢)=俊(l,U[1-七],下){if
丢.三.len()>1{万.push(中::亴(丢.三));}}}fn 兤(l:&J,丯:&[G;4],万:&mut Vec<中>){let 七=l.両();let 丮=1-七;let 丰=丰(l,丮);let 並=l.丐(七);let 东=l.丐(丮);let 佌=东.不();let 久=l.map().久;for
上 in(l.予()&丰&l.丄(七)).iter(){if 久.test(上){continue;}let Some((丌,丆))=l.仏(上)else{continue;};let 儻=l.map().丙(上,U[丮]);let 乂=G::丁(上).不()&丯[C::from(丆)];let(伃,伄)=乪(上);for
丠 in 乂.iter(){let 俀=match 們{1=>並.test(丠)&&l.map().丙(丠,U[丮])>儻,2=>並.test(丠)&&佌.test(丠),_=>並.test(丠)||(东.test(丠)&&丠!=U[丮]),};if!俀{continue;}let(x,y)=乪(丠);万.push(中::亴(vec![L::亏{丌,x,y},L::亝{x:伃,y:伄},]));}}}fn
冩(l:&J,俢:G,下:F,万:&mut Vec<中>){let 七=l.両();let 丬=l.map();let 亻=丬.valid.丕(l.丐(七)|l.丐(1-七));let 丨=亻&俢;let 于:K<C> =(l.丄(七).不()&丨).iter().collect();if 于.is_empty(){return;}let
俩=|丒:C|{于.iter().copied().min_by_key(|&丁|(丬.丙(丁,丒),丁))};let mut 俋:K<(C,C)> =K::new();if 儆{for 丞 in 冪(l,&于){if let Some(乆)=俩(丞){俋.push((乆,丞));}}}else{let
丒=U[1-七];let mut 俷=于.clone();俷.sort_by_key(|&丁|(丬.丙(丁,丒),丁));俷.truncate(侵);俋.extend(俷.into_iter().map(|乆|(乆,丒)));}let 介=C::try_from(下/10).unwrap_or(0).min(併);for(乆,丒)in
俋{let mut 丢=vec![乆];let mut 从=G::丁(乆);while 丢.len()<介{let 亇=丢[丢.len()-1];if 亇==丒{break;}let 丅=(G::丁(亇).不()&丨).丕(从).iter().min_by_key(|&丁|(丬.丙(丁,丒),丁));let
Some(丅)=丅 else{break;};丢.push(丅);从.set(丅);let 三=丢.iter().map(|&丁|{let(x,y)=乪(丁);L::么{丆:1,x,y}}).collect();万.push(中::亴(三));}if 儇{冀(l,&丢,万);}}}fn 冀(l:&J,丢:&[C],万:&mut
Vec<中>){let 七=l.両();let 乆=丢[0];let 亚=l.予()&l.丈(七)&G::丁(乆).不();for 上 in 亚.iter(){let Some((丌,丆))=l.仏(上)else{continue;};if!l.乍(七,丆).test(乆){continue;}let(x,y)=乪(乆);let
mut 三=vec![L::亏{丌,x,y}];for&丁 in&丢[1..]{let(x,y)=乪(丁);三.push(L::么{丆:1,x,y});万.push(中::亴(三.clone()));}}}fn 冪(l:&J,于:&[C])->K<C>{let 七=l.両();let 丬=l.map();let(主,丵)=侈(l);let
並:K<C> =l.丈(七).iter().collect();let 东:K<C> =l.丈(1-七).iter().collect();let 侇=|丞:C|{于.iter().map(|&丁|丬.丙(丁,丞)).min().unwrap_or(I::MAX)};let 兊=|丞:C|{let 丰=侇(丞);並.iter().any(|&仜|{let
d=丬.丙(仜,丞);d<=丰&&东.iter().all(|&丮|d<丬.丙(丮,丞))})};let 俤=|丞:C|{儈&&(l.丐(1-七).test(丞)||东.iter().any(|&丮|丬.丙(丮,丞)<侇(丞)))};let 丨=|且:G|->K<C>{let mut 亠:K<C> =且.丕(l.丐(七)).iter().filter(|&丞|侇(丞)!=I::MAX&&!兊(丞)&&!俤(丞)).collect();亠.sort_by_key(|&丞|(侇(丞),丞));亠};let
mut 亠=丨(丵);if 亠.is_empty(){亠=丨(主);}亠.truncate(侵);亠}fn 免(l:&J)->K<C>{let 七=l.両();let 丬=l.map();let(主,丵)=侈(l);let 丄=l.丄(七);let 並=l.丐(七);let 丰=丰(l,1-七);let
东:K<C> =l.丈(1-七).iter().collect();let 偠=|丁:C|{丄.iter().map(|a|丬.丙(a,丁)).min().unwrap_or(I::MAX)};let mut 且:K<C> =(主|丵).iter().filter(|&丁|{if 並.test(丁){丄.test(丁)&&丰.test(丁)}else{!l.丐(1-七).test(丁)&&东.iter().any(|&e|丬.丙(e,丁)<偠(丁))}}).collect();且.sort_by_key(|&丁|(I::from(!丵.test(丁)),偠(丁),丁));且.truncate(
2*侵);且}fn 兔(l:&J,俢:G,下:F,万:&mut Vec<中>){let 七=l.両();let 丬=l.map();let 亻=丬.valid.丕(l.丐(七)|l.丐(1-七));let 丨=亻&俢;let 丄=l.丄(七);let 丫=丄&l.仾();let 冃=if 併==0{3}else{併};for
丁 in 免(l){if!l.丐(七).test(丁){let 乆=(丄.不()&丨).iter().min_by_key(|&c|(丬.丙(c,丁),c));if let Some(乆)=乆{let mut 丢=vec![乆];let mut 从=G::丁(乆);while 丢[丢.len()-1]!=丁&&丢.len()<冃{let
亇=丢[丢.len()-1];let 丅=(G::丁(亇).不()&丨).丕(从).iter().min_by_key(|&c|(丬.丙(c,丁),c));let Some(丅)=丅 else{break;};丢.push(丅);从.set(丅);}let 专=10*F::try_from(丢.len()).unwrap_or(F::MAX);if
丢.len()>=2&&丢[丢.len()-1]==丁&&专<=下{let 三=丢.iter().map(|&c|{let(x,y)=乪(c);L::么{丆:1,x,y}}).collect();万.push(中::亴(三));}}}if 下>=亳&&l.义().伝(){let 久=(G::丁(丁)|G::丁(丁).不())&丫;for
亃 in 久.丕(丬.久).iter(){let(x,y)=乪(亃);万.push(中::仠(L::亝{x,y}));}}}}const 僵:I=2;const 儢:F=5;fn 亚(l:&J,丂:C)->G{俨(l,丂,僵)}fn 俨(l:&J,丂:C,上:I)->G{let mut 亚=G::T;if
上>3{return 亚;}for 丁 in(l.丈(丂)&l.丄(丂)).iter(){if l.亥(丁).is_some_and(|丆|丆>=上){亚|=G::丁(丁);}}亚}fn 丰(l:&J,乁:C)->G{let 九=l.下(乁)+l.丣(乁);冢(l,乁,亚(l,乁),九)}fn 仇(l:&J,丂:C)->G{丰(l,1-丂)&l.丄(丂)}fn
佣(l:&J,丂:C)->F{F::from(仇(l,丂).count())}const 倡:F=4;fn 冉(且:F)->F{且/倡}fn 乄(l:&J,丂:C,仇:G)->F{let 丄=l.丄(丂);let 乄=(l.乄()&丄).丕(仇);let 且=F::from(丄.count());let
俅=if l.乧()<=僉{且/僈+僇}else{冉(且)};俅*F::from(乄.count())}const 僉:M=15;const 僇:F=6;const 僈:F=倡;const 儏:F=2;const 佶:I=1;const 倩:I=3;const 儐:I=6;fn 兺(仩:I,丸:I,伀:I,d:I)->I{match
仩{0=>4,1 if d<=丸=>4,1=>0,_ if d<=丸=>4,_ if d>=伀=>0,_=>(4*M::from(伀-d)/M::from(伀-丸))as I,}}fn 傷(l:&J,丂:C)->F{let 丄=l.丄(丂);let 丮=if 佶==0{G::T}else{l.丄(1-丂)};let[a,b,c]=丄.佧();let[e,f,g]=丮.佧();let
mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^丂 as Z).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let
丏=(hash as C)&(倸-1);儲.with(|俇|{let mut 俇=俇.borrow_mut();let 仱=&mut 俇[丏];if 仱.0==丄&&仱.1==丮&&仱.2==丂 as I+1{return 仱.3;}let 丩=if 佶==0{凒(丄,U[丂])}else if 佶==1{let
串=l.map().valid;let mut 丸=丮&串;for _ in 0..倩{丸=(丸|丸.不())&串;}凑(丄,U[丂],丸)}else{let d=丽(l,丮);let mut 乥=[0u8;Q];for(w,&乂)in 乥.iter_mut().zip(d.iter()){*w=兺(佶,倩,儐,乂);}傸(丄,U[丂],&乥)};*仱=(丄,丮,丂
as I+1,丩);丩})}const 倸:C=1<<12;thread_local!{static 儲:std::cell::RefCell<K<(G,G,I,F)>> =std::cell::RefCell::new(vec![(G::T,G::T,0,0);倸]);}fn 冝(丄:G)->G{let
n=丄.侚();let s=丄.供();let e=丄.傖();let w=丄.傗();let 册=e.侚();let 再=w.侚();let 冬=e.供();let 冼=w.供();let 兹=[n&册&e,e&冬&s,s&冼&w,w&再&n];let 仞=|a:G,b:G|(a|b).丕(a&b);let
债=|[a,b,c,d]:[G;4]|{let(傐,假)=(仞(a,b),a&b);let(傑,偉)=(仞(c,d),c&d);let t=傐&傑;let 偈=仞(假,偉);(仞(傐,傑),仞(偈,t),(假&偉)|(t&偈))};let(关,偦,兴)=债([n,e,s,w]);let(兙,偘,党)=债(兹);let
偁=兙.丕(关);let 傺=仞(偦,偘);let 兎=仞(傺,偁);let 儼=偘.丕(偦)|偁.丕(傺);let 兏=仞(仞(兴,党),儼);丄&(兎|兏)}fn 凑(丄:G,乴:C,丸:G)->F{if!丄.test(乴){return 0;}let 乵=丄.count();let mut 乮=0i64;let
mut 介=0i64;for v in(冝(丄)&丸).iter(){if v==乴{continue;}let 乱=丄.丕(G::丁(v));let mut 亁=G::丁(乴);loop{let 丅=(亁|亁.不())&乱;if 丅==亁{break;}亁=丅;}let 丶=F::from(乵-1-亁.count());if
丶>0{乮+=4;介=介.max(4*丶);}}(乮+介)/4}fn 凒(丄:G,乴:C)->F{傸(丄,乴,&[4;Q])}fn 傸(丄:G,乴:C,乥:&[I;Q])->F{struct 伾<'a>{乥:&'a[I;Q],丄:G,互:[I;Q],乳:[I;Q],size:[I;Q],仳:I,乮:F,介:F,}fn
伒(d:&mut 伾<'_>,v:C)->I{d.仳+=1;let 互=d.仳;d.互[v]=互;let mut 乳=互;let mut 俲=1u8;let mut 丶=0u8;for w in(G::丁(v).不()&d.丄).iter(){if d.互[w]==0{let 傥=伒(d,w);俲+=傥;乳=乳.min(d.乳[w]);if
d.乳[w]>=互{丶+=傥;}}else{乳=乳.min(d.互[w]);}}d.乳[v]=乳;d.size[v]=俲;if 丶>0&&d.互[v]>1{let w=F::from(d.乥[v]);d.乮+=w;d.介=d.介.max(w*F::from(丶));}俲}if!丄.test(乴){return
0;}let mut d=伾{乥,丄,互:[0;Q],乳:[0;Q],size:[0;Q],仳:0,乮:0,介:0,};伒(&mut d,乴);(d.乮+d.介)/4}fn 冮(l:&J,丂:C)->F{儏*(傷(l,1-丂)-傷(l,丂))}fn 偕(l:&J,丂:C)->F{if l.下(丂)+l.丣(丂)>=0{return
0;}(l.丈(丂)&l.丄(丂)).iter().filter_map(|丁|l.亥(丁)).map(|丆|10*F::from(丆)).sum()}const 僦:F=15;const 儫:[F;2]=[3,1];const 儩:[F;2]=[4,20];fn 冺(l:&J,丂:C)->[F;2]{let
mut 业=[0;2];for 丁 in(l.丈(丂)&l.丄(丂)).iter(){match l.亥(丁){Some(2)=>业[0]+=1,Some(3)=>业[1]+=1,_=>{}}}业}fn 傤(l:&J,丂:C)->F{let[傮,凃]=冺(l,丂);let 偂=|丆:C|(3-儫[丆])*儩[丆];-僦*傮+偂(0)*傮+偂(1)*凃}const
僜:F=0;const 僟:F=2;const 僞:F=100;fn 傚(今:F)->F{if 今<0{return 0;}僜+僟*今.min(僞)/2}const 倠:I=2;const 倝:F=2;const 倜:F=4;const 僠:I=3;fn 他(l:&J,丂:C)->F{if 倝==0{return
0;}let 串=l.map().valid;let mut 丈=G::T;for 丁 in(l.丈(丂)&l.丄(丂)).iter(){if l.亥(丁).is_some_and(|丆|丆<=僠){丈|=G::丁(丁);}}let mut 仝=串.丕(l.丐(丂));let mut 亪=G::T;let
mut 乂=0;for 丙 in 1..=倜{仝=(仝|仝.不())&串;let 亮=(丈&仝).丕(亪);乂+=(丙-1)*F::from(亮.count());亪|=亮;}乂+=倜*F::from(丈.丕(亪).count());倝*乂}const 儘:F=2;const 儕:M=9;const
儔:F=3;const 儖:O=false;const 儗:F=0;fn 依(l:&J,丂:C)->F{冻(l,丂,(儘,儕,儔,儖,儗),)}fn 冻(l:&J,丂:C,(丟,上,亩,仉,傂):(F,M,F,O,F),)->F{if 丟==0||l.乧()<上{return 0;}let 串=l.map().valid;let
mut 丈=G::T;for 丁 in(l.丈(丂)&l.丄(丂)).iter(){if l.亥(丁)==Some(1){丈|=G::丁(丁);}}if 仉{let mut 丸=l.丈(1-丂);for _ in 0..2{丸=(丸|丸.不())&串;}丈=丈.丕(丸);}if 丈==G::T{return
0;}let 储=l.乍(丂,1).丕(l.丐(丂));let 冧=l.丐(丂)|储;let mut 仝=储;let mut 亪=G::T;let mut 乂=0;let mut 傃=0;for 丙 in 1..亩{仝=(仝|仝.不())&冧;let 亮=(丈&仝).丕(亪);乂+=(丙-1)*F::from(亮.count());if
丙==1&&傂!=0&&丂==l.両(){傃=F::from((亮&l.予()).count());}亪|=亮;}乂+=(亩-1)*F::from(丈.丕(亪).count());丟*乂+傂*傃}const 倷:F=8;fn 乒(l:&J,丂:C)->(G,G){let 丄=l.丄(丂);let 仈=丄&l.丐(1-丂).不();let
乤=l.乤()&丄;(仈,仈&(乤|乤.不()))}fn 傴(l:&J,丂:C)->F{if 倷==0{return 0;}倷*F::from(乒(l,丂).1 .count())}const 侯:F=0;const 候:I=1;const 倚:F=4;const 侰:F=0;const 倘:F=0;const
僓:M=14;const 僒:F=2;const 倶:F=0;const 儰:M=14;fn 伓(l:&J,丂:C)->F{if 倶==0||l.乧()>儰{return 0;}let 並=丽(l,l.丄(丂));let 东=丽(l,l.丄(1-丂));let mut 伋=0;for c in l.map().valid.iter(){match
並[c].cmp(&东[c]){std::cmp::Ordering::Less=>伋+=1,std::cmp::Ordering::Greater=>伋-=1,std::cmp::Ordering::Equal=>{}}}倶*伋}struct 倛{valid:G,主:G,丵:G,}thread_local!{static
僔:std::cell::RefCell<P<倛>> =const{std::cell::RefCell::new(None)};}fn 侈(l:&J)->(G,G){僔.with(|丁|{let mut 之=丁.borrow_mut();let 串=l.map().valid;if 之.as_ref().is_none_or(|z|z.valid!=串){let
伐=伐(l);let mut 主=G::T;for c in 串.iter(){if 伐[c]<=僒{主.set(c);}}*之=Some(倛{valid:串,主,丵:伉(l),});}之.as_ref().map_or((G::T,G::T),|z|(z.主,z.丵))})}fn 侉(l:&J,丂:C)->G{let
丄=l.丄(丂);let 乤=l.乤()&丄;(乤|乤.不())&丄}fn 丞(l:&J,丂:C)->F{if(侯==0&&倚==0&&侰==0&&倘==0)||l.乧()>僓{return 0;}let(主,丵)=侈(l);let mut 乵=0;if 侯!=0{let 並=丽(l,l.丄(丂));let
东=丽(l,l.丄(1-丂));let mut 伋=0;for c in 主.iter(){let(a,b)=(並[c],东[c]);if a!=I::MAX&&a.saturating_add(候)<=b{伋+=1;}else if b!=I::MAX&&b.saturating_add(候)<=a{伋-=1;}}乵+=侯*伋;}let
业=|乖:G|F::from(乖.count());let(乃,东)=(l.丄(丂),l.丄(1-丂));乵+=倚*(业(乃&主)-业(东&主));if 侰!=0{乵+=侰*(业(侉(l,丂)&主)-业(侉(l,1-丂)&主));}乵+=倘*(业(乃&丵)-业(东&丵));乵}const 倔:F=4;const
倓:F=0;const 僎:F=4;const 像:M=12;fn 全()->[G;2]{static 働:std::sync::OnceLock<[G;2]> =std::sync::OnceLock::new();*働.get_or_init(兩)}fn 兩()->[G;2]{let mut 万=[G::T;2];for
c in 0..Q{let(x,y)=((c%Y)as F,(c/Y)as F);if x-y>=倔{万[0].set(c);}else if y-x>=倔{万[1].set(c);}}万}fn 傶(l:&J,丂:C)->F{let[a,b]=全();let 丄=l.丄(丂);F::from((丄&a).count().min((丄&b).count())).min(僎)}fn
內(l:&J,丂:C)->F{if 倓==0||l.乧()>像{return 0;}倓*(傶(l,丂)-傶(l,1-丂))}const 倯:C=17;const 儳:[F;倯]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn
亢(侞:F,伹:F)->F{if 伹==100{侞}else{侞*伹/100}}fn 兟(l:&J,丂:C)->F{兠(l,丂,&儳)}#[inline(always)]fn 兠(l:&J,丂:C,w:&[F;倯])->F{let 亚=[俨(l,丂,倠),俨(l,1-丂,倠),];let(丧,仨)=兡(l,丂,亚);let
傛=傚(仨[0])-傚(仨[1]);if l.两().is_some(){return 丧+傛;}let mut 丧=丧+亢(傛,w[6]);if w[..6].iter().any(|&x|x!=100){let 並=俱(l,丂);let 东=俱(l,1-丂);for i in 0..5{let 伌=並[i]-东[i];丧+=亢(伌,w[i])-伌;}let
傈=侕(仨[0])-侕(仨[1]);丧+=亢(傈,w[5])-傈;}let 並=仇(l,丂);let 东=仇(l,1-丂);let 佤=F::from(东.count())-F::from(並.count());丧-依(l,丂)+依(l,1-丂)+亢(-2*偕(l,丂)+2*偕(l,1-丂),w[7])+亢(冮(l,丂),w[8])+亢(傤(l,丂)-傤(l,1-丂),w[9],)+亢(-他(l,丂)+他(l,1-丂),w[10])+亢(儢*佤/4,w[11])+亢(乄(l,丂,並)-乄(l,1-丂,东),w[12],)+亢(傴(l,丂)-傴(l,1-丂),w[13])+亢(丞(l,丂),w[
14])+亢(伓(l,丂),w[15])+亢(內(l,丂),w[16])}struct 但{価:佇,丈:K<(M,C,[I;产])>,}impl 但{fn new(l:&J)->但{let 価=佇::new(l);let 丈=l.予().iter().filter_map(|丁|{let(丌,_)=l.仏(丁)?;let
乨=価.key(l,丁)?;Some((丌,丁,伲(&乨)))}).collect();但{価,丈}}fn 偯(&self,l:&J,乼:&中)->P<(乚,[I;产])>{let 中::仠(L::亏{丌,x,y})=乼 else{return None;};let&(_,上,p)=self.丈.iter().find(|u|u.0==*丌)?;let
丠=C::from(*y)*Y+C::from(*x);Some((self.価.kind(l,上,丠),p))}fn 伲(&self,l:&J,乼:&中)->I{self.偯(l,乼).map_or(0,|(乸,p)|p[乸 as C])}fn filter(&self,l:&J,k:C,乛:&mut
Vec<中>){乛.retain(|乼|match self.偯(l,乼){Some((乸,p))=>{let 丹=冂(&p);丹.is_empty()||丹.iter().take(k).any(|&交|交==乸)}None=>true,});}}const 佬:C=1;const 儂:C=0;const
倏:P<C> =None;const 僆:亅=2000.0;#[derive(Clone,Copy,PartialEq)]enum 五{伙,佯,倕,}#[derive(Clone,Copy)]struct 佴{亣:M,亗:C,仯:C,伆:五,free:O,}const 僳:亅=1000.0;const
僐:伽=50;const 僤:P<佴> =Some(佴{亣:100,亗:2,仯:2,伆:五::伙,free:true,});const 僰:C=8*佬;const 儁:C=3*佬;const 僨:C=32*佬;const 儃:Z=300*佬 as Z;const 僅:亅=0.75;const 僙:P<M>
=Some(7);const 僗:O=false;const 僖:F=10;const 僘:M=6;const 侹:P<C> =None;const 侺:O=false;const 儧:M=7;#[derive(Clone,Copy)]struct 乭{乩:P<乫>,乎:P<乫>,乞:P<乫>,亙:Z,}#[derive(Default)]struct
佸{三:K<L>,俐:C,仆:Z,丝:C,丳:C,偍:C,亭:C,丧:P<F>,乏:O,傠:O,仭:C,}const 儯:O=true;#[derive(Clone)]struct 亖{三:K<L>,住:F,}struct 仡{三:K<L>,end:J,first:P<Z>,丛:P<K<亖>>,}type
伔=HashMap<Z,F,BuildHasherDefault<DefaultHasher>>;struct 优{七:C,亊:O,limit:乭,仆:Z,伨:伔,仰:P<K<中>>,侜:O,习:P<价>,伣:(C,C),}const 侶:F=0;const 倈:O=true;const 傿:O=false;const
倇:P<I> =None;fn 允(l:&J,丝:&[亖],万:&mut Vec<中>){if!倈&&倇.is_none(){return;}let 仯=丝.iter().map(|乣|乣.三.as_slice());兂(l,仯,(倈,傿,倇),万,);}fn 兂<'a>(l:&J,仯:impl Iterator<Item=&'a[L]>,(乤,不,丆):(O,O,P<I>),万:&mut
Vec<中>,){let 七=l.両();let 乃=l.丄(七);let mut 佒=G::T;for 乣 in 仯{for 世 in 乣{if let L::么{x,y,..}|L::亏{x,y,..}=*世{let 丁=C::from(y)*Y+C::from(x);if 乃.test(丁){佒|=G::丁(丁);}}}}if
佒.is_empty(){return;}let 丫=l.仾()&乃;let 下=l.下(七);let 傊=|世:L,万:&mut Vec<中>|{if!万.iter().any(|a|a.三()==[世]){万.push(中::仠(世));}};if 乤&&下>=亳&&l.义().伝(){let mut
且=佒;if 不{且|=佒.不();}for 丁 in(且&丫).丕(l.map().久).iter(){let(x,y)=乪(丁);傊(L::亝{x,y},万);}}if let Some(丆)=丆.filter(|&丆|丆<=l.义().人()){if 下>=10*F::from(丆){for 丁
in(佒&丫).iter(){let(x,y)=乪(丁);傊(L::么{丆,x,y},万);}}}}fn 係(l:&mut J,三:&[L])->O{三.iter().all(|&世|l.乑(世))}fn 乨(三:&[L])->Z{let mut hash:Z=0xcbf29ce484222325;for
世 in 三{let(乸,a,b,c)=match*世{L::亏{丌,x,y}=>(1,Z::from(丌),x,y),L::么{丆,x,y}=>(2,Z::from(丆),x,y),L::仐{x,y}=>(3,0,x,y),L::亝{x,y}=>(4,0,x,y),};let 伻=乸|a<<8|Z::from(b)<<40|Z::from(c)<<48;hash=(hash^伻).wrapping_mul(0x0100000001b3);}hash}fn
佺(乗:&J,乣:&[L])->J{let mut 丅=乗.clone();丅.伤();for&世 in 乣{丅.乑(世);}丅.伤();丅}fn 佘(l:&J)->P<K<L>>{let 七=l.両();let 丒=U[1-七];let 伺=|丿:&J|丿.两()==Some(亐::亷(七));for
丁 in l.予().iter(){if l.map().丙(丁,丒)!=1{continue;}let Some((丌,_))=l.仏(丁)else{continue;};let(x,y)=乪(丒);let 世=L::亏{丌,x,y};let mut 丿=l.clone();if 丿.乑(世)&&伺(&丿){return
Some(vec![世]);}}let 丢=俊(l,丒,l.下(七))?;let mut 丿=l.clone();(係(&mut 丿,&丢.三)&&伺(&丿)).then_some(丢.三)}fn 傣(l:&J,丂:C,丱:F)->O{let 专=俑(l,丂,l.丈(丂),U[1-丂]);专!=仄&&l.下(丂)+丱*l.丣(丂)>=专}fn
傢(l:&J)->O{let 七=l.両();if 侶==0||l.两().is_some(){return false;}let mut 丅=l.clone();丅.伤();let 佣=丅.两().is_none()&&传(&丅,1-七,true,U[七])<=丅.下(1-七);!佣&&傣(l,七,侶)}impl
优{fn 偄(&self,乗:&J)->O{self.侜&&乗.两()!=Some(亐::亷(self.七))&&!傣(乗,self.七,侶)}fn 亰(&self)->O{self.仆>=self.limit.亙||self.limit.乩.is_some_and(|t|乫::now()>=t)}fn
丧(&mut self,乗:&J,丝:&[亖],俆:F)->F{self.仆+=1;self.侖(乗,丝,俆)}fn 侖(&self,乗:&J,丝:&[亖],俆:F)->F{if 乗.两()==Some(亐::亷(self.七)){return 会;}if 丝.is_empty(){return self.value(乗);}let
mut 侣=F::MAX;for 乣 in 丝{侣=侣.min(self.value(&佺(乗,&乣.三)));if 侣<=俆{break;}}侣}fn value(&self,l:&J)->F{let 佋=兟(l,self.七);match&self.习{Some(习)if l.两().is_none()=>佋+习.侞(l,self.七),_=>佋,}}fn
亍(&self,乴:&J,丼:&J)->P<但>{let 冏=(侹.is_some()||侺)&&!self.亊&&乴.乧()>=儧;冏.then(||但::new(丼))}fn 倻(&self,乛:&mut Vec<中>){if let Some(习)=&self.习{for 侓 in&习.仭{乛.push(中::亴(侓.clone()));}}}#[allow(clippy::too_many_arguments)]fn
冘(&mut self,丼:&J,伢:F,乛:&[中],丹:&[(F,C)],乾:&mut[O],丝:&[亖],伥:&mut 伔,信:O,)->(P<(C,J,F)>,O){let mut 与=None;let mut 佽=伢;for&(侏,丏)in 丹{if 乾[丏]{continue;}if 信&&侏!=F::MAX&&侏<=佽-伢{return(与,true);}if
self.亰(){return(与,false);}乾[丏]=true;let 三=乛[丏].三();let mut 丅=丼.clone();if!係(&mut 丅,三)||self.偄(&丅){伥.insert(乨(三),F::MIN/4);continue;}let 丧=self.丧(&丅,丝,佽);伥.insert(乨(三),丧-伢);if
丧>佽{佽=丧;与=Some((丏,丅,丧));}}(与,false)}fn 使(&mut self,乴:&J,丝:&[亖],佊:&[Z],充:O)->仡{let 一=self;let mut 亘=None;let mut 丼=乴.clone();let mut 三=K::new();let mut
伢=一.丧(&丼,丝,F::MIN);let mut 伥=伔::default();let mut 乛=K::new();let mut 丹=K::new();while 丼.两().is_none()&&!一.亰(){if 三.is_empty()&&充{match&一.仰{Some(仰)=>乛.clone_from(仰),None=>{偢(&丼,&mut
乛);if let Some(习)=一.习.as_ref().filter(|g|g.偽){乛.push(中::亴(习.丘.clone()));}一.倻(&mut 乛);一.仰=Some(乛.clone());}}}else{偢(&丼,&mut 乛);一.倻(&mut 乛);}允(&丼,丝,&mut
乛);let 亍=一.亍(乴,&丼);if let(Some(亍),Some(k))=(&亍,侹){亍.filter(&丼,k,&mut 乛);}丹.clear();for(丏,乼)in 乛.iter().enumerate(){let k=乨(乼.三());let 侏=伥.get(&k).or(一.伨.get(&k)).copied();丹.push((侏.unwrap_or(F::MAX),丏));}match
亍.as_ref().filter(|_|侺){Some(亍)=>{let 傉:K<I> =乛.iter().map(|a|亍.伲(&丼,a)).collect();丹.sort_by(|a,b|{(b.0 .cmp(&a.0)).then(傉[b.1].cmp(&傉[a.1])).then(a.1
.cmp(&b.1))});}None=>丹.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1))),}let mut 乾=vec![false;乛.len()];if 三.is_empty(){for(丏,乼)in 乛.iter().enumerate(){乾[丏]=佊.contains(&乨(乼.三()));}}let
mut 与=None;for 信 in[true,false]{let(也,冱)=一.冘(&丼,伢,&乛,&丹,&mut 乾,丝,&mut 伥,信,);与=也;if 与.is_some()||!冱{break;}}let Some((丏,丅,丧))=与 else{break;};if 三.is_empty(){亘=Some(乨(乛[丏].三()));}三.extend_from_slice(乛[丏].三());丼=丅;伢=丧;}for(k,乘)in
伥{let 偧=一.伨.entry(k).or_insert(乘);*偧=(*偧).max(乘);}仡{三,end:丼,first:亘,丛:None,}}fn 仯(&self,乗:&J)->K<K<L>>{let mut 丅=乗.clone();丅.伤();let mut 万=K::new();if
丅.两().is_some(){return 万;}let 亊=丅.両();let 下=丅.下(亊);if let Some(丢)=俊(&丅,U[self.七],下){万.push(丢.三);}for 丶 in 偔(&丅,倍+儂,下,儁){万.push(丶.三);}let mut 偤=K::new();兯(&丅,&mut
偤);万.push(偤);let mut 东=优{七:亊,亊:true,limit:乭{亙:儃,..self.limit},仆:0,伨:伔::default(),仰:None,侜:false,习:None,伣:(0,0),};万.push(东.使(&丅,&[],&[],true).三);万.retain(|三|!三.is_empty());万}fn
倽(&self,乗:&J)->K<亖>{self.仯(乗).into_iter().map(|三|{let 住=self.value(&佺(乗,&三));亖{三,住}}).collect()}fn 亭(&mut self,乴:&J,乼:&中,丝:&[亖])->P<仡>{let mut 乕=乴.clone();if!係(&mut
乕,乼.三())||self.偄(&乕){return None;}self.仆+=1;let 乱=self.使(&乕,丝,&[],false);let mut 三=乼.三().to_vec();三.extend_from_slice(&乱.三);Some(仡{三,end:乱.end,first:Some(乨(乼.三())),丛:None,})}fn
佔(&self,丘:&仡,丝:&[亖])->F{let 丧=self.侖(&丘.end,丝,F::MIN);match&丘.丛{Some(丛)if!丛.is_empty()=>丧.min(self.侖(&丘.end,丛,F::MIN)),_=>丧,}}}impl 优{fn 兒(&mut self,丳:&[仡],亂:&[P<F>],丝:&[亖],(乺,亄):(P<C>,C),严:乭,乏:&mut
云,)->P<C>{let 乺=乺?;let 冫=|丏:C|亂[丏].unwrap_or(F::MIN);let mut 丹:K<C> =(0..丳.len()).collect();丹.sort_by_key(|&丏|std::cmp::Reverse(冫(丏)));let mut 亗:K<C> =丹.into_iter().take(亄).collect();if!亗.contains(&乺){亗.push(乺);}let
mut 亹:K<K<J>> =K::new();for&丏 in&亗{let 丘=&丳[丏];let mut 傜=K::new();if 丘.end.两().is_none(){let mut 乊:K<&[L]> =K::new();let 丛=丘.丛.iter().flatten();for 乣 in
丝.iter().chain(丛){if!乊.contains(&乣.三.as_slice()){乊.push(&乣.三);傜.push(佺(&丘.end,&乣.三));}}}亹.push(傜);}let 乵:C=亹.iter().map(K::len).sum();self.伣=(亗.len(),乵);let
mut 乯=乵;let mut 与:P<(F,O,C)> =None;for(乡,&丏)in 亗.iter().enumerate(){let mut 乞=if 亹[乡].is_empty(){self.佔(&丳[丏],丝)}else{F::MAX};for 伆 in&亹[乡]{let 丩=self.兼(伆,严,乯,乏);乯-=1;乞=乞.min(丩);}let
乨=(乞,丏==乺,std::cmp::Reverse(乡));let 俄=与.is_none_or(|(d,t,r)|乨>(d,t,std::cmp::Reverse(r)));if 俄{与=Some((乞,丏==乺,乡));}}与.map(|(_,_,乡)|亗[乡])}fn 兼(&self,l:&J,严:乭,乯:C,乏:&mut
云,)->F{if l.两().is_some(){return self.value(l);}let 亣=乯.max(1);let 伬=match 严.乞{Some(乞)=>{let 争=乫::now();let 休=乞.saturating_duration_since(争).div_f64(亣
as 亅);乭{乩:Some(争+休.mul_f64(0.6)),乎:Some(争+休),乞:None,亙:Z::MAX,}}None=>乭{乩:None,乎:None,乞:None,亙:(严.亙/亣 as Z).max(1),},};let 丷=俼(l,伬,乏,None,(None,None));丷.丧.unwrap_or_else(||self.value(l))}}fn
兾(严:乭,亣:M)->乭{let 争=乫::now();let 伌=亅::from(亣)/100.0;let 丶=|t:乫|争+t.saturating_duration_since(争).mul_f64(伌);乭{乩:严.乩.map(丶),乎:严.乎.map(丶),乞:None,亙:(伽::from(严.亙)*伽::from(亣)/100).max(1)as
Z,}}impl 优{fn 兿(&self,丳:&[仡],亂:&[P<F>],丝:&[亖],(乺,乲):(P<C>,佴),(伂,乏):(乭,&mut 云),)->P<C>{let 乺=乺?;let 乸=if 乲.伆==五::佯{五::佯}else{五::伙};let mut 丹:K<C> =(0..丳.len()).filter(|&丏|丏!=乺&&亂[丏].is_some()).collect();丹.sort_by_key(|&丏|std::cmp::Reverse(亂[丏]));let
亗:K<C> =std::iter::once(乺).chain(丹).take(乲.亗.max(1)).collect();let mut 亹:K<K<J>> =K::new();for&丏 in&亗{let 丘=&丳[丏];let mut 仌:K<(F,J)> =K::new();if 丘.end.两().is_none(){let
mut 乊:K<&[L]> =K::new();let 丛=丘.丛.iter().flatten();for 乣 in 丝.iter().chain(丛){if!乊.contains(&乣.三.as_slice()){乊.push(&乣.三);let 乕=佺(&丘.end,&乣.三);仌.push((self.value(&乕),乕));}}}仌.sort_by_key(|(住,_)|*住);仌.truncate(乲.仯.max(1));亹.push(仌.into_iter().map(|(_,乕)|乕).collect());}let
乵:C=亹.iter().map(K::len).sum();let 凊=if 乲.free{伽::from(伂.亙)*僐/100}else{伽::from(伂.亙)*伽::from(100-乲.亣.min(100))/100};let 冈=Duration::from_secs_f64(僳/1e6*俽().min(100.0),);let
兛=(凊/乵.max(1)as 伽).max(1)as Z;let mut 乯=乵;let mut 与:P<(F,O,C)> =None;for(乡,&丏)in 亗.iter().enumerate(){let mut 乞=if 亹[乡].is_empty(){self.佔(&丳[丏],丝)}else{F::MAX};let
偞=|乯:C|match 伂.乎{Some(乎)if 乲.free=>{乎.saturating_duration_since(乫::now()).div_f64(乯.max(1)as 亅)>=冈}_=>true,};let mut 乸=乸;let mut 偏=true;if 乲.free&&乸==五::伙&&!亹[乡].is_empty()&&!偞(乯){if
乲.伆==五::倕{乸=五::佯;}else if 乡==0{return None;}else{乯-=亹[乡].len();continue;}}for 伆 in&亹[乡]{if 伂.乎.is_some_and(|乎|乫::now()>=乎){return 与.map(|(_,_,乡)|亗[乡]);}if
乸==五::伙&&!偞(乯){偏=false;乯-=1;continue;}let mut 伬=乭{乩:None,乎:None,乞:None,亙:兛,};if let Some(乎)=伂.乎{let 争=乫::now();let 休=乎.saturating_duration_since(争).div_f64(乯.max(1)as
亅);let 乩=if 乸==五::伙{0.6}else{0.9};伬.乩=Some(争+休.mul_f64(乩));伬.乎=Some(争+休);伬.亙=Z::MAX;}let 丩=self.兽(伆,乸,伬,乏);乯-=1;乞=乞.min(丩);}if!偏{if 乡==0{return None;}continue;}let
乨=(乞,丏==乺,std::cmp::Reverse(乡));let 俄=与.is_none_or(|(d,t,r)|乨>(d,t,std::cmp::Reverse(r)));if 俄{与=Some((乞,丏==乺,乡));}}与.map(|(_,_,乡)|亗[乡])}fn 兽(&self,l:&J,乸:五,严:乭,乏:&mut
云)->F{if l.两().is_some(){return self.value(l);}match 乸{五::伙=>{let 丷=俼(l,严,乏,None,(None,None));丷.丧.unwrap_or_else(||self.value(l))}五::佯|五::倕=>{if 佘(l).is_some(){return
会;}let mut 乀=优{七:self.七,亊:false,limit:严,仆:0,伨:伔::default(),仰:None,侜:傢(l),习:None,伣:(0,0),};let 丘=乀.使(l,&[],&[],true);乀.侖(&丘.end,&[],F::MIN)}}}}fn 冤(也:&[亖],丝:&mut
Vec<亖>)->O{let 乜:K<_> =丝.iter().map(|r|r.三.clone()).collect();for 乣 in 也{if 丝.iter().any(|r|r.三==乣.三){continue;}丝.push(乣.clone());}丝.sort_by_key(|乣|乣.住);丝.truncate(僰);丝.iter().map(|r|&r.三).ne(&乜)}fn
俻(l:&J,严:乭,乏:&mut 云)->佸{傩(l,严,乏,None)}fn 傩(l:&J,严:乭,乏:&mut 云,习:P<价>,)->佸{俼(l,严,乏,习,(倏,僤))}fn 俼(l:&J,严:乭,乏:&mut 云,习:P<价>,(乞,乲):(P<C>,P<佴>),)->佸{let 七=l.両();let
mut 丷=佸::default();if l.两().is_some(){return 丷;}if let Some(三)=佘(l){丷.三=三;丷.丧=Some(会);return 丷;}let 临=|亣:亅|match(严.乩,严.乎){(Some(乩),Some(乎))=>Some(乩+(乎-乩).mul_f64(亣)),_=>None,};if
僙.is_some_and(|丗|l.乧()>=丗){乏.end();}if 乏.农(l){let 三=乏.丗(l,临(0.4));let 兄=三.iter().any(|世|{matches!(世,L::么{..}|L::仐{..}|L::亝{..})});let 他=僗&&!兄&&l.乧()>=僘&&l.下(七)>=僖;if!他{丷.乏=true;丷.三=三;return
丷;}乏.end();}let 伂=严;let 严=乲.filter(|乲|!乲.free).map_or(严,|乲|兾(严,乲.亣));let 临=|亣:亅|match(严.乩,严.乎){(Some(乩),Some(乎))=>Some(乩+(乎-乩).mul_f64(亣)),_=>None,};let
mut 乀=优{七,亊:false,limit:乭{乩:临(僅),..严},仆:0,伨:伔::default(),仰:None,侜:傢(l),习,伣:(0,0),};let mut 丝=K::new();let mut 丳:K<仡> =K::new();let mut 佊=K::new();let mut
侄=false;let mut 亭:K<中> =K::new();let mut 乆=乀.习.as_ref().filter(|g|g.start).map(|g|中::亴(g.丘.clone()));while 丷.俐<僨&&(丳.is_empty()||!乀.亰()){let 俶=match 乆.take(){Some(乼)=>乀.亭(l,&乼,&丝),None=>None,};let
丘=if let Some(丘)=俶{丘}else if 侄{let Some(乼)=亭.pop()else{break;};match 乀.亭(l,&乼,&丝){Some(丘)=>丘,None=>continue,}}else{乀.使(l,&丝,&佊,true)};丷.俐+=1;let 傓=丳.iter().any(|p|p.三==丘.三);let
亘=丘.first;let 傟=乀.亰();let mut 丘=丘;let mut 偷=false;if!傟&&!傓{let 也=乀.倽(&丘.end);偷=冤(&也,&mut 丝);丘.丛=Some(也);}if!傓{丳.push(丘);}if 傟{break;}if!偷&&!侄{match 亘{Some(亘)=>佊.push(亘),None=>{侄=true;亭=乀.仰.clone().unwrap_or_default();亭.retain(|a|!佊.contains(&乨(a.三())));let
亍=乀.亍(l,l);if let(Some(亍),Some(k))=(&亍,侹){亍.filter(l,k,&mut 亭);}let 乘=|a:&中|{乀.伨.get(&乨(a.三())).copied().unwrap_or(F::MIN)};match 亍.as_ref().filter(|_|侺){Some(亍)=>{亭.sort_by_key(|a|(乘(a),亍.伲(l,a)));}None=>亭.sort_by_key(乘),}}}}}let
兞=!乀.亰();丷.亭=C::from(侄);丷.仆=乀.仆;丷.丝=丝.len();丷.丳=丳.len();let 仧=||严.乎.is_some_and(|t|乫::now()>=t);let mut 亂:K<P<F>> =vec![None;丳.len()];for 丏 in(0..丳.len()).rev(){if
丏+1<丳.len()&&仧(){break;}亂[丏]=Some(乀.佔(&丳[丏],&丝));}let 伍=|亂:&[P<F>]|{let mut 与:P<(F,C)> =None;for(丏,丧)in 亂.iter().enumerate().rev(){if let Some(丧)=*丧{if
与.is_none_or(|(交,_)|丧>交){与=Some((丧,丏));}}}与};let mut 与=伍(&亂);乀.limit.乩=严.乎;while let Some((_,丏))=与{if!儯||丳[丏].丛.is_some()||仧(){break;}let 也=乀.倽(&丳[丏].end);丳[丏].丛=Some(也);丷.偍+=1;亂[丏]=Some(乀.佔(&丳[丏],&丝));与=伍(&亂);}if
let Some(乲)=乲.filter(|乲|!乲.free||兞){let 乺=与.map(|(_,丏)|丏);let 俎=乀.兿(&丳,&亂,&丝,(乺,乲),(伂,乏));if let Some(丏)=俎{与=Some((亂[丏].unwrap_or(F::MIN),丏));}}else if
let Some(亄)=乞{let 俶=乫::now();for(丏,丧)in 亂.iter_mut().enumerate(){丧.get_or_insert_with(||乀.佔(&丳[丏],&丝));}与=伍(&亂);let 乺=与.map(|(_,丏)|丏);let 俓=乀.兒(&丳,&亂,&丝,(乺,亄),严,乏);if
let Some(丏)=俓{与=Some((亂[丏].unwrap_or(F::MIN),丏));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",l.乧(),乀.伣.0,乀.伣.1,I::from(俓.is_some()&&俓!=乺),俶.elapsed().as_secs_f64()*1000.0);}丷.丧=与.map(|(丧,_)|丧);if
let Some((_,丏))=与{丷.傠=乀.习.as_ref().is_some_and(|g|!g.丘.is_empty()&&丳[丏].三.starts_with(&g.丘));丷.仭=乀.习.as_ref().map_or(0,|g|{g.仭.iter().filter(|p|p.iter().all(|c|丳[丏].三.contains(c))).count()});let
mut 丑=l.clone();for&世 in&丳[丏].三{if 丑.乑(世){丷.三.push(世);}}}丷}fn 军(严:&dyn Fn(乫,M)->乭,mut 乏:云,俠:impl BufRead,侑:impl Write,)->Result<(),乙>{let mut 仍=佃::default();丱(俠,侑,|伩,亱,丗,乆|match
J::read(伩,亱,仁::侨,丗){Ok(l)=>{let 亡=习(&l,&mut 仍);let 丷=match 亡{Some(习)=>{傩(&l,严(乆,丗),&mut 乏,Some(习))}None=>俻(&l,严(乆,丗),&mut 乏),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丗,丷.俐,丷.仆,丷.丝,丷.偍,丷.亭,I::from(丷.傠),丷.仭,乆.elapsed());儹(&丷.三)}Err(仿)=>{eprintln!("plan: cannot read the input: {}"
,仿);"WAIT".to_string()}},)}const 僸:P<F> =None;const 儮:O=false;#[derive(Clone,Copy,PartialEq)]enum 佂{侪,亦,}#[derive(Clone,Copy)]struct 仓{丁:C,kind:佂,伅:O,value:F,}fn
亀(l:&J,丂:C)->K<仓>{冎(l,丂,儮)}fn 冎(l:&J,丂:C,冽:O)->K<仓>{let(主,丵)=侈(l);let(乃,东)=(l.丄(丂),l.丄(1-丂));let(佑,份)=(丽(l,乃),丽(l,东));let 佋=佛(l,&佑,&佑,&份);let mut 万=K::new();for
丁 in(主|丵).iter(){let 俔=丽(l,G::丁(丁));let 伅=乃.test(丁);let 丩=if 冽{佛(l,&佑,&俔,&份)-佛(l,&份,&俔,&佑)}else if 伅{let 傹=丽(l,兪(乃,丂,丁));佋-佛(l,&傹,&傹,&份)}else{佛(l,&佑,&俔,&份)-佋};万.push(仓{丁,kind:if
丵.test(丁){佂::侪}else{佂::亦},伅,value:丩,});}万.sort_by_key(|o|(-o.value,o.kind!=佂::侪,o.丁));万}fn 佛(l:&J,a:&[I;Q],g:&[I;Q],b:&[I;Q])->F{let mut n=0;for c in l.map().valid.iter(){let
d=a[c].min(g[c]);if d!=I::MAX&&d<b[c]{n+=1;}}n}fn 亪(亀:&[仓])->K<仓>{亀.iter().filter(|o|o.value>=僸.unwrap_or(1)).copied().collect()}fn 兪(丄:G,丂:C,丁:C)->G{let
乱=丄.丕(G::丁(丁));let mut 乢=G::丁(U[丂])&乱;loop{let 丅=乢|(乢.不()&乱);if 丅==乢{return 乢;}乢=丅;}}const 倱:F=10;const 僶:F=100;#[derive(Clone,Copy)]enum 佱{佈(M),么(C),}#[derive(Clone,Copy)]struct
亜{丱:M,俞:佱,}#[derive(Clone,Copy)]struct 佄{丁:C,ours:P<亜>,侐:P<亜>,theirs:P<亜>,今:F,}fn 冡(l:&J,丂:C,亀:&[仓])->K<佄>{let mut 万=K::new();for 举 in 亀.iter().filter(|o|!o.伅){let
丁=举.丁;let(冕,侐)=倾(l,丂,丁);let 並=与(冕,侐);let(凂,凁)=倾(l,1-丂,丁);let 东=与(凂,凁);let 丱=|a:P<亜>|a.map_or(僶,|a|F::from(a.丱));万.push(佄{丁,ours:並,侐,theirs:东,今:丱(东)-丱(並),});}万}fn
与(仜:P<亜>,佦:P<亜>)->P<亜>{match(仜,佦){(Some(u),Some(t))=>Some(if t.丱<u.丱{t}else{u}),(u,t)=>u.or(t),}}fn 倾(l:&J,乁:C,丁:C)->(P<亜>,P<亜>){let 丬=l.map();let mut
仜:P<亜> =None;for 上 in l.丈(乁).iter(){let d=丬.丙(上,丁);let Some(丌)=l.亲(上)else{continue;};if d!=I::MAX&&仜.is_none_or(|u|M::from(d)<u.丱){仜=Some(亜{丱:M::from(d),俞:佱::佈(丌),});}}let
下=l.下(乁)+if 乁==l.両(){0}else{l.丣(乁)};let 侢=match(下,l.丣(乁)){(下,_)if 下>=倱=>Some(0),(_,丣)if 丣<=0=>None,(下,丣)=>Some((倱-下+丣-1)/丣),};let mut 佦:P<亜> =None;if let
Some(侢)=侢{let 于=l.丄(乁).不()&丬.valid&l.乍(乁,1);for 上 in 于.iter(){let d=丬.丙(上,丁);if d!=I::MAX&&佦.is_none_or(|t|1+侢 as M+M::from(d)<t.丱){佦=Some(亜{丱:1+侢 as M+M::from(d),俞:佱::么(上),});}}}(仜,佦)}const
倲:F=10;#[derive(Default)]struct 佃{偼:BTreeMap<M,C>,}#[derive(Default)]struct 代{企:K<(M,C)>,什:K<(C,C)>,back:K<M>,}fn 伞(l:&J,丂:C,亀:&[仓],伏:&[佄],丝:&mut 佃,)->代{倿(l,丂,亀,伏,丝,l.丈(丂))}fn
倿(l:&J,丂:C,亀:&[仓],伏:&[佄],丝:&mut 佃,俖:G,)->代{let 丬=l.map();let 丈:BTreeMap<M,C> =(l.丈(丂)&俖).iter().filter_map(|c|l.亲(c).map(|丌|(丌,c))).collect();let mut 丨:K<(仓,佄)>
=K::new();for o in 亪(亀).into_iter().filter(|o|!o.伅){if let Some(r)=伏.iter().find(|r|r.丁==o.丁){if r.ours.is_some()&&r.今>=0{丨.push((o,*r));}}}丨.sort_by_key(|(o,r)|{(-o.value,o.kind!=佂::侪,r.ours.map_or(M::MAX,|a|a.丱),o.丁,)});let
乌=|仜:M,丞:C|M::from(丬.丙(丈[&仜],丞));let 偬=|亸:&BTreeMap<C,M>,佟:&BTreeSet<M>,丌:M|{佟.contains(&丌)||亸.values().any(|&u|u==丌)};let mut 亸:BTreeMap<C,M> =BTreeMap::new();for(&丌,&丞)in&丝.偼{if
丈.contains_key(&丌)&&丨.iter().any(|(o,_)|o.丁==丞)&&!亸.contains_key(&丞){亸.insert(丞,丌);}}let mut 佟:BTreeSet<M> =BTreeSet::new();for(o,_)in&丨{let Some(&偮)=亸.get(&o.丁)else{continue;};let
俩=丈.keys().copied().filter(|&丌|!偬(&亸,&佟,丌)).map(|丌|(乌(丌,o.丁),丌)).filter(|&(d,_)|d!=M::from(I::MAX)).min();if let Some((d,丌))=俩{if d<乌(偮,o.丁){佟.insert(偮);亸.insert(o.丁,丌);}}}let
mut 什=K::new();for(o,r)in&丨{if 亸.contains_key(&o.丁){continue;}let 丫=丈.keys().copied().filter(|&丌|!偬(&亸,&佟,丌)).map(|丌|(乌(丌,o.丁),丌)).filter(|&(d,_)|d!=M::from(I::MAX)).min();let
傰=丫.map(|(d,_)|F::from(d));let 侟=r.侐.and_then(|t|match t.俞{佱::么(丁)if l.下(丂)-倲*什.len()as F>=倲&&!什.iter().any(|&(c,_)|c==丁)=>{Some((丁,F::from(t.丱)))}_=>None,});let
催=侟.map(|(_,t)|t);let 傱=match(傰,催){(Some(u),Some(t))=>t<u,(None,Some(_))=>true,_=>false,};let 俎=if 傱{催}else{傰};let Some(丱)=俎 else{continue;};if r.theirs.map_or(100,|a|F::from(a.丱))<丱{continue;}match(傱,侟,丫){(true,Some((丁,_)),_)=>什.push((丁,o.丁)),(false,_,Some((_,丌)))=>{亸.insert(o.丁,丌);}_=>{}}}let
mut 万=代{什,..代::default()};for(o,_)in&丨{if let Some(&丌)=亸.get(&o.丁){万.企.push((丌,o.丁));}}万.back=l.丈(丂).iter().filter_map(|c|l.亲(c)).filter(|丌|!万.企.iter().any(|&(u,_)|u==*丌)).collect();万.back.sort_unstable();丝.偼=万.企.iter().copied().collect();万}const
倳:F=10;fn 偋(l:&J,丂:C,丌:M)->P<C>{l.丈(丂).iter().find(|&c|l.亲(c)==Some(丌))}fn 傞(l:&J,丂:C,上:C,丞:C)->K<C>{let 丬=l.map();let 亮=丬.丙(上,丞);if 亮==I::MAX||亮==0{return
K::new();}let mut 万:K<C> =(G::丁(上).不()&丬.valid).iter().filter(|&n|丬.丙(n,丞)<亮).collect();万.sort_by_key(|&n|(l.丐(丂).test(n),n));万}fn 仅(丑:&mut J,万:&mut Vec<L>,世:L)->O{let
偾=丑.乑(世);if 偾{万.push(世);}偾}#[derive(Clone,Copy)]struct 众{俯:O,guard:I,停:O,傒:O,}fn 仭(l:&J,仍:&代,亓:众)->K<K<L>>{let mut 万=K::new();for&(丌,丞)in&仍.企{let 冓=代{企:vec![(丌,丞)],..代::default()};let
侓=傡(l,&冓,众{俯:false,..亓},);if!侓.is_empty(){万.push(侓);}}万}fn 丟(丑:&J,丌:M,上:C,丠:C,仇:O,亓:众,)->P<K<L>>{let 丂=丑.両();let mut 丿=丑.clone();let mut 三=K::new();let(x,y)=乪(丠);if!仅(&mut
丿,&mut 三,L::亏{丌,x,y}){return None;}if 仇&&亓.guard!=0{let(伃,伄)=乪(上);let 仉=if 亓.guard==1{L::亝{x:伃,y:伄}}else{L::么{丆:1,x:伃,y:伄,}};if!仅(&mut 丿,&mut 三,仉){return
None;}}if 亓.傒&&佣(&丿,丂)>佣(丑,丂){return None;}Some(三)}fn 傡(l:&J,仍:&代,亓:众)->K<L>{let 丂=l.両();let 丬=l.map();let mut 丑=l.clone();let mut 万=K::new();let 丰=丰(l,1-丂);let
mut 乯:K<(M,C)> =K::new();for&(丌,丞)in&仍.企{let Some(上)=偋(&丑,丂,丌)else{continue;};if!丑.予().test(上){continue;}let 仇=丰.test(上);for 丠 in 傞(&丑,丂,上,丞){if let Some(三)=丟(&丑,丌,上,丠,仇,亓){for
世 in&三{丑.乑(*世);}if 仇&&亓.guard==0{乯.push((丌,上));}万.extend(三);break;}}}for&(丌,丞)in&仍.企{if 丑.下(丂)<倳{break;}let Some(临)=偋(&丑,丂,丌)else{continue;};let 儾=乯.iter().find(|&&(u,_)|u==丌).map(|&(_,c)|c);let
且=match 儾{Some(丁)if 亓.停=>vec![丁],_=>傞(&丑,丂,临,丞),};for 丠 in 且{let(x,y)=乪(丠);if 仅(&mut 丑,&mut 万,L::么{丆:1,x,y}){break;}}}if 亓.俯{for&(_,丞)in&仍.什{if 丑.下(丂)<倳{break;}let
于=丑.丄(丂).不()&丬.valid;let mut 且:K<C> =于.iter().filter(|&c|丬.丙(c,丞)!=I::MAX).collect();且.sort_by_key(|&c|(丬.丙(c,丞),c));for 丠 in 且{let(x,y)=乪(丠);if 仅(&mut
丑,&mut 万,L::么{丆:1,x,y}){break;}}}}万}const 倴:I=0;const 儥:I=1;const 倢:F=0;const 價:O=false;const 僕:I=0;const 僋:O=false;const 儌:O=false;const 傽:O=false;const
僑:M=7;const 儨:M=14;const 儓:O=倴!=0||倢!=0;struct 价{丘:K<L>,偽:O,start:O,仭:K<K<L>>,亀:K<(C,F,F)>,伳:F,}impl 价{fn 侞(&self,l:&J,丂:C)->F{if self.伳==0{return 0;}let(乃,东)=(l.丄(丂),l.丄(1-丂));let
mut 乵=0;for&(丁,丩,亻)in&self.亀{乵+=if 乃.test(丁){丩}else if 东.test(丁){-丩}else{亻};}self.伳*乵/4}}fn 习(l:&J,丝:&mut 佃)->P<价>{let 争=l.乧();if!儓||!(僑..=儨).contains(&争)||l.两().is_some(){return
None;}兲(l,丝,儎)}#[derive(Clone,Copy)]struct 佷{仩:I,亓:众,促:O,伳:F,俭:O,}const 儎:佷=佷{仩:倴,亓:众{俯:儥==2,guard:僕,停:僋,傒:儌,},促:傽,伳:倢,俭:價,};fn 兲(l:&J,丝:&mut 佃,乐:佷)->P<价>{let
佷{仩,亓,促,伳,俭,}=乐;let 丂=l.両();let 亀=亀(l,丂);let 伏=冡(l,丂,&亀);let 仍=if 促{let 俖=l.丈(丂).丕(丰(l,1-丂));倿(l,丂,&亀,&伏,丝,俖)}else{伞(l,丂,&亀,&伏,丝)};let 丘=if 仩!=0{傡(l,&仍,亓)}else{K::new()};let
亪=亪(&亀);let 净=亪.iter().map(|o|{let 今=伏.iter().find(|r|r.丁==o.丁).map_or(0,|r|r.今.clamp(-1,1));let 亻=if 俭{o.value*今}else{0};(o.丁,o.value,亻)}).collect();let
冗=if 仩&4!=0{仭(l,&仍,亓)}else{K::new()};Some(价{仭:冗,偽:!丘.is_empty()&&仩&1!=0,start:!丘.is_empty()&&仩&2!=0,丘,亀:净,伳,})}const 儠:&str="׳椮浦粜顯漏煵波螲〴ꁜ却⬖ﾊ瀄颡뷻쓓퟊㧉鵃ꨠ渠诡懕豐퀊틞ⴂ⦃맷꽩灹칁쿜埓㞄뾢ῂए蕰穱茄⻯逎黷䒌䝷㐺亮φ䨋ᢞꦏ㠬Տᜅ᷊Ⴒ꺬뱌蔆悸ቝ蘱ꅺ쏉묇踗榴뾵碴ꀊ˯᮴莈繄探ꉷ襩鋊㍄탊赍䮟ᳺ囔ᬡ狮죇ꥻ镵葛⤈齢⸫ءؚ矹쭐쨒걕钣有㔑畳짉谶漰᷄纼뜺剷Ĩ翾쳉鍞ꋤ`柫볘뇣駟氯襟弸僸洂౓먨৛罆쯙㒫銷驯Ღ꽖據䋉ྏ护뷨䌞鎡篻ꦆ轛ડ蹮ኌ팱眄얜ƻ㖪ࣩ樖讞魞컙旻ꯚ찧鳄㯹ť캹剪詨댯画帙᪒爠盭늓ਲ켃ࢪ琳ೡ懊吾᭹睆줾䡋獙㴉봂➜삜푎郆થ괬⿬ṓ悊ឩ堤湹潰੬뻹틫⭸耣ધᔉﴱ垭䯁걙ꊒ边氤Ƭử㵒觷쉴䏉宎患䭟숾嗏橣Ⱃ鼼廚鮒鍶ⷭ求㻅穻빃咤㸱皪䑲ﾃ穔︓컝됶㜰ぅ妼梩鮯ਚ梣닏謏척漥⇽阔ﬞ廧䋐旟昛ಉ⬉㤀픲㒒薑间砰闈䛌Ĳ올媯ᩩ泈朡㕵饚ו䜛熋谷➭쌳떾쉻暻䒭ꅵࣳ᡺顗䎞᳃习뺰⡻樸❲笞ẟ㩴⛐䱿뽆喞ﰘ袃涸泮Ḇ㕴គ＂₶㑮툀혣힓ᤀ繨ᑧ벳娘ⲧ렎⃽䦖˺ಆ殜涝齫ף茒ꚙ䙫ꤖ諓此≕봤∲㣾㹥팤ྟ펀ᜱ荬犅䊠鲎셎㯢똺㣫쵵ⷍ绕뙁ඍ㾞톴骨Ӛ널㞼쫄貶㐍ᘇ㼮퓌㨚婠䦇⩣ǜ႑譇瘺䟖煦䠷۠ђⲤꬣ镯挎䒎좿ᙼ㷹꣊⮐槢뉷ຣ힥䶏ꄈ睍Ꮷሮ䎽㩭굗彦橞䆨❡ᡵ澭䭼ꦅ宒鐸옖回雸岟礔錯Ż⺾⢸꾻䪖턉᧟떞醌ꓘ힓ⴔᒒ鞙睼쥟ꐼࣾ쾄Āħ؁몱▏ꄧ䑎㳨獼뷮ꎀ찿ﰈ厓਌珜ⲵ啫뻫灕湘ⲓ㜓曩ẋ燛絣瑭㣽鳮〮羌鏥∶˞琓੆걄⋰㲉ᮩ햀涣瑏渐骩᳦谊뽬⾅浇થ⴨Ą釔틯ꁶ캫㐜㇓Ό灕妚ꎆꁦ袈粹旯䆿鎮矛뙰첦䫳ꆍ薿馻Ⴤ徚ꁍ窳ꮌ轞ɕ⠸ꗤ䷸ꇈ밙ꌭᚈ꿑헦碗୞쟨ₛ㣚援篴⃢㞠⿐崜쨼△쮿♌ઇ填ċ깵莑퉜娴凌쉉ᡆ紐惲Ꮷ⛆筄䆓ﺳ磐菀ऀ簉ܝ豻꧿쀇瓢ᙄ╸禗䊅ࠣ싈벑㪒ﺜ쾵흛岂ͰⷫԊ㚘扙嗝⦦蹰뎄ꖤꃱɖ泡誳冡韬嶁礀㙐ﾷ졗ꤟퟚĊ⨈쑭៽廆喆旮燔ⲳί枖㪸캔啟㔶ⲉಧ밋쿌펍搒캋洋轺膹궯⛏턥褈俚㺱┷݋䠧꘢旾쎜鼾팅뒎䫦怫풴씰杼眸礤ᥐ뗌꛶͞뿸㋚孃衫ｭĲ鼀䳖䩎캢ꊩ耭堠裶᠖榉灾뿼楎ⶦ⟭௯쵍悊邷鮤⊝炭卺ີ噕뷯뛧뷴뇔ᆼ艆줠䞓푱嚛䱴禿⼮燨天䡘ꀀ뉙슯왦哎꘏✚寷枘圫꿇┫籍㒆Ĕ妰㤻뵝霂Ṻ뇔숌ų颃ᦣ돶꘣ᗲ㨰쎕䕉ⓥ⩕霂ᦕꊡ齾Ꮆ઄ɺ觢쮉缯因蒾㩳㵟䲤悵쒀⏥ओ泀ⶲ돦瘩葑點獇蕑걱嚆뇌찿땀滐鼁ӀƢૹᡂ⫈稍理䍆狑힊쩳䗁쒏焿ⷐඉ혖㕟ﲌ枠极養䝕믩臘熎籩齚눳氁ꞩ링쟽珨㝐ף湑ꆜĒ뎃덟该覕呋竹囎ꕎ㈕倭毒嚁䏠ﴹ鑺퀘᳟䟓渺䪁懩Ċ侂췴펡誂萪ⶅڷ贇枠ﾔ帺阷勯銫릅붸ᝢɳ䎛腓ƃ⇉혵倚鉄龚┨曞肛ᬊ洏횷䀷璟뺽픻躔탡騂諯㎂犍ឩ륃㚃낉皕엽멽呐嶦딏掠伎罹芸˦ᙎ咙ぱ䟹ਈ苕迫ⲷ爭ﭽ뙿롏ﱽ᜽ⵉ晚ޤ偤艹꼈숹⵾൓ྠഡ杁㩰㩓ꀘ얝愋⓮휦炘Თ㕑溞Ʋ埓骣㬋࡚༙ꡯ彵곘ఔ၎誌뤻鰩톂ꦢŦ螠哠喐붗趓鎚贰ᚒ꠿扣桃䔿׋쌢뜢녢떯⾤乞ꓺ廙橬視秳亠㶲金띅绒ᑊѰ푿鹮牱䶠⥌Ɵ뫲塰瞽ප譓곽龄㈚ꍈ洱ꠊ嵂妩擿㕊钺摠霦᥅Ċ揗荁㑕ὒ婧勉뇁⤡퀁὘絥闅譡ቜᒴ耊隘顑솞溣䈧喐鐡具怉ㆍ䄻↉氍᳕巏㿀锵⾺畝ﺓ㌘ﻀ䀧政塱鵭뱲瓬퉩꫄庙གᄃᅃ挂饼ᤵ䜦㾎힂ᵠ໛Ĕ俦孇囬酵赋ᦳ줰⠴ꯐ錂祜歍᭍튓혀뚠⑋乷ᵱ圤屌媇ꇯ頊䳞♝耥朁❨じఘ⬮ʑ᎕ꬦ交ಚῧ鑾氭䯷鿭퀤념蕿䧾긏嬗ᢜ獚ሏ摒休ᑫĞ睒ⶲ䉮䁬䗹ᥒ셐ᅉ㨓驽ﻊ鯞砉铏埱ꟃ㥋钳돮㰪҃ໞ흿運㈩⥴鑸嬴拽㒽髀麶⢄왬䄫孻㫷ഀ蚵揟邏ᣋఅ訤樌遹袎询榙걒啄퀚㧰襄⹟ɮڦ嵍슾ȹݰ晣毁Ŗ貱跭ᤁ臝㚋術紧득㥽੾軌๩빽깜ᤈ竾䑻橣౗帉欞팵趽삸歳灙ㇵ䞜磖長熱츊鹫઱↞懇䪥◺䒗㳆ꀫ㸢뫩⸶똤粦ࢉ進뛘裡힭Ǟ껝걒箁줊뉽恹陊丬患㠇痖⇊탔誉욯⹨밙뵡勘Ƕ㏝쬥씪爍ﱮ뮫䔎ꩢ抾묡薡涅氂䅄栙⫊㵮蜾㠃牙埯ꢤ⁆띏伴館犽혌꒕㰠봽栺횊觽숐䗭뿝縅䄑Ċ鏆䢮᛿凚懅ᔆ㺮捆嶴༂쌎䉕ʹᓛ勅ᵝἙ噰䖛셷ᜅ㺐汸番⩜⚘젎叉䗹腓ꞇ퇝늿軽ꭢ궰➋헢⤳戸햖峛鼫乑ㄜ妐韍纏ﲪ涊世뒼Ọ靭顭ྍ㚨탩ㇵ돇ƃ늭ㅝ稷Ⱝ┹獚経쥩ꀥ헟鈚ᶪ푬ᡦ䡨㊕㼤೺鲞ꢵ뙈Ἃ熿첁⪌ޢ杢魖兂짼迊欔ﻩ蟢洴䞈簔皽槧彲澣擝镧欭뽅鼄䕈뜷᷺洇ﳱ愘䂛볕ሦ㿷蟶鹓䰽Ĕ묳眷Ř䫦䁈㹼Ⓑ牉梩娮ↄ뒊囶⇷꽶뫉韭睥읷썊謣澻쳩ச㤂늢ǀ裯巴돏胫囎돰캎㉥氫籬ꡲ澑唙蓮뼏얳ꮞԾ➍뭞귭襗⨁⽜亼黮睾锗ꘗᗝ憎䚃䙕㤶Ğ硛Ұᴋ됲쥫矵鸬䫂糮骶⻬䡣ᢧ驄ꨝ䴊ࠒ爋ᜎ侢悴辧添घ惙査턪칿圐筢ऴ㤟䔬륿ꛀ婾銷诰렡奥睛폏宣鏰맭ꬠ渽欈ㆴ帞ባϷ寰郷䄯픞牭ᙑ붨أ딩擾夡噻㢷뱜漍緫㴪⌡並䈷덆ꑥ苂獳춆ힽ≞适딉咛挘鶳뵨﬈゜ᕯ㯮넰⼗৅䷱Ꮒ稰裴키賬栬옧ǥ外䓴㸂ꆐ毭ﲺ磐⪶몞ㇾᰊꉘ஍釋礻ର還境ĩ坵ᵬഅ▋绳篓ꃱퟆߟퟳ넹駕챭騛규嫤ㅮ듨뢠剽媡㞃넍뱅䧛㙟洄޸㗴᜵헭귎㸀폂蝜⇧减뭙빻뢐꒽쀦厅뛑쬑鲌푇㖅࢐㈼듨흍릷⵴졺劆Ĩ製ජൽ陾킛娭ﾸꁎ玮뜌癙缃童໘输溵⋴Ⴌ갟ﱖ㯇烘飨枬⌿᚟䀅䒡蚽䂶㲂高₾㹧瀣ࣧ荋䐩둙觅鹛鸭霒㺍땭齍៓孔뎥ˉ긡ꊁ䷌ꨮ擋䥁ǞퟘĽ쵞捶䳁墨Ď矠૏䑣᠕畋鬋槻䳔紮秠鬆閊ᯋ䣿ꝟ散雟鑀㪚琱⚰鍌⢲楋謯屡䩙됟ᢊၠ躴嫛鏆삟★୑罭⤍˙ꗩ巔ץꛘ忶ꪧ騅⺠㆛ᘧ∐凋Ğ睒蘀呗㭚ꑍ飡渋눾둈坛㔨褸ⴙ轖긺赲봇킏⮀⠡極舓鐃⺗⣺蹱欮팁쎀꣘뚟尊䖈⯀౉哬컐贆䎖톏࿽澈财⬾羊㪷钼蜝繼↰꒨ꪨ尘┎較懻㱎Ğ뇚ⷄ栈쯖冬鋰蔈橵♙䟧ƀ煄뵏ﻊ䎑㪞숾鸥垸ㅃ㙭᷽ﲭ늑谂ꖎ鈌㭷ᗬ蕻훢털ꉼ쪕㍂줾왐瑍篇笍厙〧⮀䳋༞픨悙ꎙ㳒큠䴞厤뭒㓤콭붴߂躺爬␨酫ⓟ䒘꧘錋흇垸輻퇙筂鰞ᶿ⎍味豜Ⲫ궤᭓黫ྂၝ༷鮅ⱹ懞奈䏪衶惤⩤␍㣪쀇쩔湃攄崣ꊮ䙊麏䝠携ꦋ蕋䆳鯒憾譆襚잯땧룗䰵Ċ侚騳⯰謝ॼ駕ꮦ폽儽䓢퇟Ἢ疖평늞躶廈㇅㾽㥭⏦൥楝짊峝껅꿙飃ꩣ⪨랆澰⍞骐䮓믔척띎ᙎ稢؇ഃ촥㔄ﳰ䧇格➰ບ撩༱͕Ῥമ劘㷲パ囫᭖▾㱦ෑ튛馎㑢종︰韙퀏㌢븣䇾聆襆觀뚓짖㪳釤ꦱჱ稙䍣黇錓䜡橂럽讁碲ʮ㏷좌ꃟ첓崶燝쳅ꭣ꟦㻧収햁ꧦ됚鄇咷૘ʁ鲹ो鐍周慧灢簍㱣餡쾚⚫갲銖̍媞ⴹ뫴㫤뀡絠්則ᘼ峈䪨쇁ᔨ줮紶띎著餢朚ዽ띚삫샲雥纭䨋涫䄵ᅼ뽌吋㝍袭ꄳᘷ⸟嶿䓏⒢ꕤꇘ쬽栛祯Ĩ齝綱鸕엁昪勅폦娳톣竰誾ꊫ걨왱쁎픾ꇆ톀秹௔䛲Ϗ澧姝᤼僳椐帀ീ蝛൯㝗✨㑼卟涍쑞杴싹㡶톿杈翽ƴп㟆ꖿ튤밻墔䍵♘ꟺ㊘玳觏ﺫ쥂湔亼Ƥꇐᇚ驳씜ﭞ曝ഩ嬳薚ﻓ樇犎앐廽᪛⑌簪띶嶡渄ḯ⬗錹샤풜⿸㚂묒䳄ⲗ䌅㊦黩儅ॼ掻ℝ蜑㽒Б혆ܷ蓩᫕碭⾾≡䶘ᖴ첊ҷ䞌몞妼휆ꕲű㉣뼋汞苛Ĕ俩穨贞옟佩ꌁ쳍鰿㲴럖賶ᖲ쬁壇ꦧ숍鴲┇鎷⌼뉫囆︃졈㋈ⲷ唬ꘇ鋾䫗ꢛ㺇疯⡇梖澷稅욟㉳৵織뛖ホꖾ骎䲺蘭灖斏목⫌ऍ앩昁Ƙ觙畻΋雿᫗ꔃ嶐⒥￧襱摒쭳䝞뼝瘙ᘅᰠ﨧蝜큌蠏緶⤬봭䐡䱃෥삫뎖햄븴㧇迡忪뉺앬⚰煃ഐᷝ휰膦뀭厌珈ߧ켃Ώ᧯ᾐ븻ğ畆蛜ณ༳宫ᆒ鳟粜⟔ご蜵ⴏ̨鰊姷挊荰囆廋ㆁ퇼﹍ᓭ쭷泎潯都⿌忨욎儉쓓᝖泳盘봧瓟帔嘟⹲╷뿤䌶顝餃藉㼸깤⸅⇣䦜Ⰳ땒ӕ惚磖฽ސ៝䆰넣施땉尋欯弛䵅懠垩쨫鴂㱒ᦥ誜䏆緭磫㤆ᩭ䕈羡粿虓麬뗅ꓰ㧺ർ彌৚ꄊ啛γ兞붘碒̗녡칪퀚竡닖゚齛౓ꦉ솊坻᜙遍㼣銂◉ἝĲ올嫔쯫䶏އ醩俄ₔ녰骨䀑鼠퀲뜸⽵㋦쌽泄䁷걀慡鉌列讂쒏ᏹ䄲驼憷철﮵⺢硖ꖁ됊笥廚쪹씡拵諶澈楋庯襾玏硢ꨥ׶쵏딝훨涝Ỳ㮨挼瀌뛓全縘Ĕ兾헆굊⢴籁Ͱ筣瓢笗꼎呣➤橦훣ᇗ噫닣䄤楢뱻ⱘ휕헙魻䯗璿㔆颙ᓢ䱳⯗쉒籥᾽텨끆얄䱪혰㬴ꗨ⋉崒컂໾汨鞟㬤챑䨉读䈻輂ᵝ몏˛뎔膤꿓ᒷ죦㴑⩆墊儙鴐몎滵ꯃ㹈茏찙终褋僵◓隅鼿뢚䰼攒쭙옳騤趤⊯ኲ哣꾐嬺樀ᔖ뎧魯꠶䒽耫簒㿂洁㹴䥢酄﫳啭騽爝隯큮ࢦ⡠Ċ넍ធ樳릕术綢︩ザ뚋ꋥ猺谙말ഐ漫ᇰⱓﯙ芛晰赢Ą熡Ⱳப▝ｱ萨跕༰쭹휍趦ᇩ䲇㬎핗ｯ뿎鵋껢쵹ᵍ뎸襮㬠尨뺅ﵪ톼र액䒇燜ퟕ鈘쑳ăᚽ잽冋爿ᆟ蠔申眆뤏㝏삽◙諺殳傗噊鵃뎆ೋፓ묦뼃虧홠剱ƌ餳깒ࡡ鷀Ǉ↹몗鯴グ૽⌜鍙㶔廾ᤨ਀菗㹤㲿孆龹⋁㢗碭㸻곢䩡賙࡯᝝”귅ῧ㣾竵罫孍땴⭜툾명⨧ﷸ郂ゆ㱔ũ昼㱥䘒甋꘿绻布曮鼀쎤뜍낒ᄿꉪ鼳ł鱟䄢ꀉ兕ꍻቺ仁耱⧤㱾훩㳮悆⍙瓼뺼꓁ᯘ᭪濾頺掜ㅬőĴ㬺쩢䍗ᒄ㬔娙䶗寜퇦רႭ䧓띾䠈≳ⱕᥜ흍骕▥ἵ㜸䕹懠巾ᐔⶤ扊쬏௏ᜑஒ䌰눁⾞䢗彵훝塛װ怂鱍鋊鼦损ᖇ몛찥踁쪆틮䣿솆佁⼩뀍⌦Ġ栜錮쀅挣Ⰾꙛ秭竳蝓돈嬎ศⱈゝ맯뤂㤈‘㫔ᐖ畨㏐䡍拰ퟴ⢒䬗ದጸ浃ྫഁ弧䕡幘ꡐ㡡廴䉊ᷱ亱㻊艊᫶ܶ뼌췵ꂦ橴濭Ⱉ버㉅빗돟࿃嬨Ԝ赀⹫䰶뾘㮞菽伸ⵀᾷ祝㻧ｻ籼鿯쪩瘾ٹ秹嬳ᇼⶎ쎓ꋽꎕ㌩캿㈵㵂Ͻ胅￠嫤♲텶驫는꺗矷뫮橤ᎏ䂢椛䯾傿偽Ỿ嫄釟ᥲ甩謥땀₶痍葂♾쵈蛌편̀藣拫蹀톛召ⅶ㶏䜎䩥ೲߝ妚㓵渠Ḋ릓꜏౐뛲悴㽤ꗤꦝ퇨멐ꙇ홊揵ܴ跬㪝舓䃪⥰鸹廪细儀﹦朩䋙︊숞溤꽥뾂仉㫖㽮ᒀ룏뒉毀額ㅩ☓햋ฤĪ咮댆䊗⩁ꄶ쵪䋫㴺閜◆왫滳罣㼴ɤ竘髐檜갖⊃꒱ꆤႠ㪻皘슀팰難ầ㕌睉쏧㱍ჷ姶୯姀窷ຽ耭ᘽ⌠鑦쀢霪倁ၙ췞츃㞑㶠醯Ĩ䮼㵓⿍ޤ᳴ሗ槅︸攸ꏽ⫧庌᩿⧲怹竿䤂㓨䙲꛿抢郶봣执걇왴Ꝛ궸似끘釡膅䁨ሶ⫺韑ᖹ淼즪㯻兛隤灵츂퀝ᜂ턣相炁팤뚴扦囫Ĩꢊ喞饈瑸䗛뜂೩苮斣㪇ᐜ縒냣쿳啲撶㕭郾활ᘔ출懚戗볻駂걶輕٘ۛ旟ශ꫼癔ఀ彜겂雿㩲납臂ꇥ칤ᜥ㐹睕剭︊慈ކ듒蒦Ү쒝쒀⨕ꗉⓂ談኱꛿䵴Ė㚜ʹ紁䐶槞㕁쫄諿㉣孿ꆦ궗夙肬斔ﬄ辀ᢇ瑫Ⓢ徳稗辭嚃朠馽⮧匭ꬎힾ㑩⥈퓘瘺ፊ녧䪍쯂쪡쩸萼Ჯ抇㟻ᇭ᭢ྭ笕靹엃서⮮㓔텚袁⓲ᒒ졗Ĩ黁텚콰旓䙏姵੒䵖⢒桳톼릮蚂鑖䑥薴ၾ씖묚䔋ᱹງ竽럤ꀲ㕀‾놻⽨ݡ岗铏ܻ耽맍ⷬ쀐叹䶻侚腺㉍섛葠ࡽ蔘㗑㾵侅紹끺〺೑哔얬೜ᩀߵⰽ뢶㱺㎐掗滣ꥺϳ誐鎸ﯔ垅ᾳ呑ڹ㙑⎎要易鈜赵轍䦠瀫춓魵袖﹪쑟篎ꑪ㛦鄲䗩쒞䵧孴䖰ꀣ蒐蘺饒閤᭫ᚦᢢ⫝̸蟕昶睫耧胇畠Ĳ욄⬓칱郸䵱᷁ꔷ䁢⢐๔ﲶ슝秓嫌⼆彁끾⊌轂눂下不ͺ뒆蟠풂牝릹隡뚀芖混鍠酃䎐℟㛅✡ﲡᾘ⪍뇮物瑴源ਹ彠Ꞽу㰗❘뱶鑫槣Ƈ몢ꖩﲤ쎡㦩៩᭤䋖䃝荾罆죔镏ⴡ梜铓␔萵ꦊᦔ͎豊㇙銴㿿脮髞⑦銣羸部匽橥瑴垉䓢齦撎랚辶ￂօꏡṊ㥪ⶻ⟷扈ᥭ뾾얐澢〔㍅ၶꭴ翊ť俾皇硷ꖄ갽⻅튶ꁢ䁶襇涳獭灵턙榑璼兀䡃宀福ﴺි⡘➑ᐆ鉞숦妌쾡뢝舘☚ￎ콋菪䯤嫹⼮刋甆譶鄵ތ㍘⦞怿寕쬋迍筬쉽虯ꉭꬷꃲꝃ去ꯏĲ옭⧧녳禪ꉲ斉нݪꎍ膘睞㥉勴귥ŧ쟃⻱琙䶴ⵣ䀲庈貾Ꭼ닾眐蛯㣿붺镈昚꺰攀剢頻ሴ킛벼崝郋憜쀭ྟ侪㚌퉪탆ꪍ蟈猲塞诘戥韔Ĕ倕䬎ⳉ㑙ꎊ糃퀠콠逍ᰕ륝햫䆩㔚茩徇೘懈Ꮠ߾퓛떠ׯ읹膘谲ɳ㲼⢰屢в榵Ｃཏၐ籴爠务뽈掏㏳蜶妸杴뀻標霌੉࿁좬銕ҙ價傯濨䴺鮗畏䭋蠅Ἣ릷썾㞭麆켔ᮖ㖉ͳ᏿㹩葐枃좢迉䭃옙赥य귟鎮㘛ꞑꠌ怢ؤ⯔셃揽ḛ鸃ﶀᕥᛎץッቃ擆ള㶬攗륃峕㈕➥垧왚硐Ċ⯹蜭伢껷郣䒘殕욻ї⋻꾴٩챊탪茟╞⤽腍㻤궸픢쒚妕囇늱廪睡䖑벧ڮ耉❶븭጗狧믟淳ᏹ๳돸⳿ꋑ홫厾慝歇柔噻閆燭씑⤘媧͟ﭢ羀ɳ袄♑㬒짦꣇旇䥤袷琍첧験⭝ԇ瘛콝禢焧踏펖ｖה㑗㵑惼ዹΧ먹顱䏬⍶ᣵ机뒺蘝줙塱ᒘ祩쿀穟➻ꕕ鞜䠧ᑅ뷪뻢ㅈ葑䭱띹鵞ꨞ筚㶤Ĳ쥌䘛䝸䦠喝Ꞻ縓徕䫀긎㪅⻝䔳亱▇ꃣ嘊⿺肉祘垷ↀ嬀귲髎͓牏閾탯ゼ೒拉灪✶绐磨姇ꭘ쌺껥耾ꚲ퐀ɀ練骘優弞쾃副셡訧❸묣ߤ塖倝︉꽌쯭맧㯕埍㽴﮻욅ꓩ䟴⹞俞긮咉腀쓭帤뇈薈趍봢쓪䯯랤뉨할텔壳ꩆ褴얷຀렺㤳⚣떫칝靕㴦騪嵉ㄬ䨋秡꾦䯣咷溾ḹ䕩彿컆쾡謭⃦Ğ瞂ﻄᬼ쉲阺᝱ሒ玊뀙틶똹㋬軥ɀꪅὑ嘿巃の皰윥㕸⧊廠呎ޚ㣨ﾧ㼧횰ᴍ璒᪇싒묣㛹玓쀝朐렣䬜灯䕄虍俢⒇狞䔗ퟄ馄輁䶍⛧Ĩ鼛틜㭳㋹ⴓ횺椮Ⰹ吰ꈇ뱼拓ថ≀㫰齁ﾈៀᥪℍ괍躜䈬㊻놳蜾⧆洸銬処㫛鉿襉㨗탟仆웄꣱⠰䛆ﵱ櫰녟돧슗ᑃ盦ၑℭ餣︕ⶺኩ⠶秲䌯抛Ĳ뱡䞂꥛·ﵨㄯ껲ㆬ覵刱轇㞋叡ꦮ薯㳦ᴂ伂칹㽛ඃᠫꅝᜊ璤餏ﰴᘗ඾뼊꓇㻏冫䷣穃鈏醅உ옽츝ꖹ궼饓酳㻔ᨭ笂ঢ଎짻ᣏᡸﭕﬗ껄ꭲ႗Ğ睒鹙㞊ꛎ쁒ⴣ狖簄飛✀茜籋篇оⷈ಍ꥢ͜剎ᯑ䯨ￕ貃捒雴웯㾘ⴶ児팦쵳놰ꑬ鲻岩ꎮ䬔쯜衏긠迿굉䠮郲顇㖬釆㛇ᩁ䠳먍𢡄ⱘ蝧䒏ȑ旂칞㡓䏤쪟耤葸㾗ﻐ褐ظᗂ挱ቒ愁㡾ﲽ憎늂徯䖛Ὥ㓽탏伄ꭗ涡ⅉᾴ藚᜙羙਩・紻土ḿ䓷菻䔻뀴嫍㠞܀ꯛ㟨蘐炉宨ᴃⴙ柗䈿Ĩꄈ鳝筆ᨇ痀㯳솧삯붜ᥠ牀硑揬燭莄↨뢰雍兦콊镧哬ཀꡗ쇆券먢뼒伭麵燧〙矩匯鼪䶅፮⯮䒥뢘࿰껜僴㺘腧ゃ샜첎䓻贏嗟柩遜ﯮ⾎봾菔ĳ鱄髣凃ᄧ䙫㫓ꆪᙉ慭憕ꒊ貮鿨穀叜隫猺ᐪ悂㙸᫵尝햊㒏⛫뾱涫颉林吃⺃ⰱ㺇魓뫪料밂史斍뙴ɗ爾၆Ἳ鏫炖᝷槽㾷晄ෙৱ崙ᙾ죜얪Ĕ冥넰␭즕씺搱ў㍱赬䲣峐咶༿釃㣮璯硽䔦冫ꊐ⏼繵ܒ㹨뜧披潷퇀뗊胒섞秋餡㧜씮๚蜫피ⱷ唗㼽ꌝ癋푘尿쵧␋唚녭〚ㅜⲻᔯ좢蓙俰稦Ĩ麿䣟ꍟꞎꂚꖂ懲ꂯ㒓씘뎂ʬ᥸뮥䄝벚ޣݖ褏͜蔥㗒偻뜋熴ꄬ抦㳔ᗨӽꬥ猳杕홴曁烿蠹ल驝ᆭ鷚慊卆Խ扣漰㯃ꔦꤸ戜廑褵惵ꯒ⢛꧲䳞벝튓Ĕ俥⛔ᇞ褛脈服啀菇떢憍瑍㙷褆왹軬쭢殄尹ꌴ⟧쿿ꄉ塜̚蒒㬗⪚猌ᢔ몗̚ꀬ⩚츜ﰧ콱틛땭ᔑ侶䏖悪犋迓僘⧿䊣慱鹟콖랞ਏۆ䲼儦逤﩮홪荁Ĩ麿鶁耷䭲阕邳튑䦫㽆痠䨵蜴⫪ᢍ춿悎丕뤦榏㑼抩ຍ骦䵤ⴠ새啉䭍諝ﴪ폧蝒٧ෘ鱰꿊᩸㓡弜㬿驤혞䚯폟的艩넟藵햚﯂甥ꀦꟉ醼뙯䟬뾆彀ݓ䝎괟唁췻䎦Ꝝ柑흎凮峁ጇ냶냨ᅲਐ⚳덣ﱐ１ᬓ饒뺘ഽ䄑貺⬐Ṉ瑈趈퇁ㅻꎜఎ뤇劳Ϋ兟岓굌뽛є泥䝥鶣季쬠ꠣо䦌䝖統ᑰވ殘ꁆٮ搁ĬꟄ屜므揋䥵똬甊飼폇볍徙థﺼ寚琴谗⠔쟹俢䰁涎あ倳̷ļ꠲阊鵳宓ꀫ㫪˳⦪Პ䅠ᵺ䤺竪䀙쾏ꊛ鞒뒘᫟Ģ慙瘨瞉珮顁뼴ヲ哬Ĳ올寥脽拉쫻魯㾭膕▍銰䆊䤕쌶﫪褵ꘟ甧鑩巟杯癙垶㧹↾ۏ濪惮㳍쥛ꕆꡅ픝ᔉᬤ忽៘⌛쵙풤ᴐ匥⭩ꟹ᤭쪫רꊸ띡慙蟶⒭羒猄௪䇥鞩꒜Ĳ옳稻ਉ＾ꄇᓴᷔ큕伭䰇殉耮㩟庳༟⡍ꛇ᭵渾錓ླྀ唃駴ﺓꊕ鸤갍Ȧ嗝읎僳䧦쭁맱曏ᏻꨙꍞ瀱覆䟁鯦䔕Ẋ쬰ヲ긮里⴫媽謖了把尒㿩壱ꔶġ閬ᜂꊄ展䄶偯蚰ↅ뇻Ⱏ贍彸萓笙ȳ毚伒诖녖悸烼⺴ﯭ쀶ໟ᩶윓옼팕臧略宆뿢뀨좢ὔ駗໘㙚䠭챑磊왌砜ჟ轕闙乃ꚅᨔﲦꙜ茵᮶濠錡쮉蠡ĉ岪ᩇ柚✹⼊᮷姬︡诚㷎菓뤦霙崙駣腥Ὣ˱媩梎↿ᬜɼ硱餱嵑ꖼᤩጟ飫툰魕曋ꓒ笟画떊긋퉠哥웋ꛅŕ⻜톟墲ꁱ쌩뉱띹ꦦ穕苂걋⿻熥ﰥ־霿꽑겷ᗲ圀遷ꎈ뢞詵᧗䫒뿑릘ꖷꂶ鮂㪌黺툭ꆵ샂僲࢏벗쩊薏䁭쑄㲨ග〯쳏ꂢ鱡軖왘ⷨᤶ퓽㮖ཚ㠡煪ḯʗꯞ陋껆ﳷ芄胄ꝝ핕幂ꄥ밽惧桮抵栋Ĵ쨌爭휏㋒鎭ဳ置䟅乼톡₄ᨽ㟍ꇚ꘳涸恸坞㎵踹䏙ة矅벊ꄄ湬ᣎୃ幌᳆爌韈ꂳ፡ﰆ࿹뱘⏫ኍᩔ⣘韬ꬍꁵ씒蝔눦㾯恜㎟踧聸㖯愄轭➮ӂ㉩웂섵Ｐ饂ꊕ쁰〳吭훠ꐪ欴్데꾎䯋鞯麄쬵Ꮟ쐄剺⤮楟鰂묊拲袆䕌捺㰃鼑⪖뵾᭬෨섷Э篷㘻》ំ嬺荂㞳ᢢ럽艮顑ﮗ傚௢뵥䥽䥄˭㞲⦮鿬Ęﯷໜ஌颴巵曝渙᳖쩼ϒ餰㰢쮒庭뗭訕锫䷇ꁲ皉බ⨟ꭕⲌ외츫劌舆֞辕涃謸歸⬍᝾꜌핯鼔ޤມꏾ䔚砥唞ꡀ앵覇숹彴톒ﶸȽ떧风섔ᔢŨᙿ䳣鲙ꖔ喬ⵟꭘ䰙뇨傦唜ᒸ屰䷂젘籁ꩉ璥뾜供픧磢蟀閝址䇴黝໧䛪滟型휁鍜鹪䐹줥亾ꀃ鹁ꉧ甠㍣鄎츤퍜䭁๊곀麯顰덬㼵巴ඣ姢︈Ɨ䅐쁦因쾁鬳ᒥ烱꾂湒㐶獲綁′↓Ꮪ㼬Ⅿᛱ✬კ邙娳慳ߕ漋뤎꿢첕ᰲ煖㐭쀆都鲖堨쀰䏅丆㽁硱㛆騔됆鷴㒲㔱づἊരꑷ湠꺇࣍⍢埋苗㺅笮仡Ċ㉆㍅ᖳ샴촆ત悒꾘ࡓ烷灋楟Ⱍ㯜鉚䢰㕝ꭽ曵栘㊬鋿叞뜦瓰ﳺ옎㲆ﱫ䙆댽騮征觜磣犺롛鷟婓띲ฐ并挩⬛꫏烵⭬闡坞뙹Ѐ毡ꇋ￫䲨ﯪᶙ늉뫇ĩ虈貎솭䪥㭜봐Ⲳ輁ꯈ闉跴鹊꿺틅莧龛扯魊ǭ薌湮㔢菖릪㒚矉㩦㢼晑퍋﯎ﰀᅠﶭ냊ꃕᵗ徾썮뱜鲕婿䗋睭鏀娭쎀ꢘ䓿➼㽶䖾镝漣糄ਜ਼嗍Ĳ오봫㘎힃ᇧ㌀從퟊孪쾲ᗴ᯻⨌膼潕蹦䖅Ὦ둸⅊춳ҽ儘饁曖ዲ䁀塴溺䪅祖΍똆ﭓຑ곛慵祇ឥ㿋㴗湅ꎼ陖瀐᧾쁜⃒坟Ꜳ쵁垇肱榈䷪满ȹ쯓聺몀縐槑陲앩渆뮮쌒ꛨŠ齃좷봼鮧떳㌲觲矏͂ᆣ팤㖛쿖㑪雤ガ힒ㅁ炓ߴ烅⢊뾠驤擮鶓汢夷洽첺䍀俥떔胺ꁊࣉź᤬ᄈ뉘鶚ড়밎받ጅ媞퀲㑕哯텯條蹔ױ飚┮閰焖҂螗፵䘡컍姆ၗꔀ⠲積䭥᩿⿍㰄愄㧋ྛẨڹ谁坪쨵嫘⫪탐郰퓯⩛⁊嚰ᕼⶃ쪺䧏湃纾鐴率ĥ聜紳窌쳶瓲듙㠮죱丢୉쵩䏕ე᭲泆헵빀⃿熽碙Ɥ㦶ც률ｐ멐黏䙣꜊編顒ว◪鋌シꞐ䣄謁驸놰핕ोᢓ⼬ࡊ处㜠ᮞ蝽ｦӉ䌉债섖婯Ĩꆮ憵⻘㯱躖ｹﾱ砅ꎿ鎜唘馔쾰ሪൢ⒦쎒晣쌭ෙ꩏㏓墤䚬驣Ը䮣䛼蚕억捅᪗ꫲ胑묅㮪ↈ遉烆檥ꁔ毗ﻜ䆆梙﹪夤哻㘥敧㊢ỻ诀ĕᰨ䙍⨔퇼瓐硈脞챕깥ᳮ㦞싕䤗戙웝崣䥼瞹痄⢜႖憋᫺㒆ꅘ橊ﻑਖ夲໡맠ꛠ흱噶﯃ੰ揚ᰉ广鰹⪋橅浖߹겍猖띮悏ᔉꂏ睫幸ਫ਼웢ꆀᬛ徦罱឴Ĳ쥌䕕ﻸ锲ቌ煏糾擠♀蒳菉㜯୞䦜蝁힬ᇩ쯨浤Δ⼁吿笥쾦沙訟䵵牣뎒ᅪƊꋇ脺헦걭좍后였쐚솆渀諄収粠ⶕ䕡橤ﯛ瘽촖꼭䑿꿹娝屇ᣮ眳ꤍǞ뗵㇎ዛŝ宎雠匶⥏ᓹ⠡⚋屮洏蕀ॿ底⊒ㅦ᫸鱨ᦊ뱀埈뼍菻오傮㈋㶻月ﯵ计塹ꁫ餈鈊暉혚ﲠ祝묄槉ꓹ岣䝬᷉ᐾ餪淮鑿㼝꿄Ⳡ凱♫ė㓛풓쌜홙⡎ӽ쇱ǁ堮串泼ᐻ옚졣ᛧ볳䣿佧橯韶鍡ᑐⲈ۲⚬쏯㐰烫䢃쑑㉭묗䚗摄痛석雰ᚰ奿뫟⾱탯鐪㔤莰歂㽯빑Ꝉ꘬꼬㿾呾Ğ禯ँ⍡矐쮉ꌑ䓹顰돌ኂ컢䩻窃饦繣؄麦㜌냜ౡ贺阕ǂ㾩۳枎ꝸ溣ﲰ넶煸䡎䊚Ὥ굮칭쿮횸᠐їⳳᔲ̒뷎뗻ꩮ淋鰽⺬糍ϖ嬉ꗄ굒ㅭ鍘ķ꒢㜫쿻땉揜정惺ၱ씰콱ꔄגּ癆렞戍ￃ∢渹썫嶲䨡넥꥟碔䈄셖ꌨ㉾⨻䢕㷈榈⹂鼰쭣譮횮븣წ副칬⋜셡咅Ḕȑꍩ韽彸嚌룷쟀Ჸ娆쓯濧㎇㦉꛹Ċ㉃뷄㽴䡽둿ꖒ벌ꄖ㯡ꐝ槟ꄐ皮謚⭽遮砾ᄸ᳋힊盂龃擯ॅ邤ቔיּ긦彐볔㘱⥜슩㸭쓢⤎㛈嫗⩣੹랿겙뭶䬊浢ῥ廝쐜쩲阌ﾸ䄓㠘磱䷒ꀭȹ킶鑁쫎ꃟ⭄②寪籓싔斣﨩텗猄肟珪뱝歴﹯俒堲枺眦桀鷏窐㦯࢚ꏈ䮡鍅잁䩥守熧⊂铈㙍䠛츚㭹霨娣搷᪄辚锞〧夻㳡䠡乞ጤඡ攘湟賐㋅泐ť俼⚴쵞措衉鈦䁴作评鱻爊쑦喕튅㦍퓳妺䰥ಢ꛹揔૟ꤍ䯃☖꽴㝳콀ⲧ鸒者⯣篓⏥囗㈡钇兞壖ꙿ呼卛㍬怑䄬ꯥ퀭⛧葸಻囡웋굍☔좴﫜㸛䙌⣊瓂Ѧ爨剥香龅퟉五뺅멮ﳮ⸾쓜뚻谶헛칚菇墲糣饪鬸디银◅铨䕩䧽ࣄꀬ먙׎酣ᙳ匉䌾滔멍圠듬⒑쵈솄摯꼟鯖ꞥ∗欍៉ꔤꨋ孪脐ˑ败↯媿币킎蓺壺㮰欦ꯨ簱Ĭ왍ࢠᰢ뜯뚤젝⭷㐬툾쮃閣鉵恬核꛴ヱ軟箪訔勵畊㵏፹戔䳀Ⓢ᭒톁덮㩴傌投⾺㓟궆怇뿺㑧㡎穓❴뵶č͟仼횪ދᘛᑢ녘ਆ濐ꨧ㥽綪闹๧뉧Ꮛ把䵗䁊ꒀ濙⒋崬뽫ﲊ틌拲弯᏷㽟갊廘韠瀙ꫲ䀦ෝ䁥㿆㌐쪤煶ݎ㯐辫ʦ⢔嵯蕉쁘ﵱ컬㊷恝⒧〰릑ă㌿妘ᢉ볖볐韃悻ᬸᖘ淀ඔ顥欹倻ଅல馇⺆ԓ烖Ｐ㺼ᡴꏜ抶⓷鏿퉇뵫᫇麚꾝媁붚鬾넝㔨囂瀂ﶭ蠙㦤౮ﯦ坻ꈫ퉅衆煺찘齎䯗푅⣯盰靆쯿фϰ㏐博ꖇꞀ驒뜷Ჭş岴医㶝疎漧硝㜬璼蛅訂ꡋ⩣ᓬᘮ狽鲓ퟣআﱆሼ㈤ᵯ뤵惕㌍飱熄䪋礼紅㞉宱잉㫛쿸꺮钷脬ఢ䞱떴훒遀䳁贐蟋劭䠾剝늨ˮฑ鸴ċ㤙ℵ੐첋ꧤ㿁ᆷ蕵詧ǥ粃쳿툁销峵檤粵泠뉽孑鵆컛ⶲ䨇御锈༚縖帤밲뾼❋啿ㇺ邕益劇찷ퟬ냗␓㲇턫梵疢呖첹葖‱㩱᰿ౝম㫌㲹⅀옕龀㰪ૻ灹Ĩꍓੵ嗫⁼ￌ串࠵싉⨸幍囩܇ꦁ꘧똩얶ᡌȺẊ⻿ⶠ㰟舄ᛊᘥ鐗诼샤媸꠷⇃綥曅̚ꖔ厖鸥荣틩君ꆥ䷃朷빱᪎ᇍ㎡䄏헫ዜ闏˾욷Ƀ굧짡匯刺묠첔馇푫Ⓐꛧ뗦꾝꬏鄱礯፶밪粉ꞈ엷凌禼䋓닮携ᒓ㭀᫺韤僝衕㘊㖼体撓ཟⵠᾛ䑐걙땴ᠬ툡ﳟ㛿䑲眠㏔렊퇊܄嫰㗮቉წ梁੼콻疭ꥮ膂浔⛂퀢坳䆣穜竒፣鲣࿚䢱짏ጋ၊∧퀕벃᱐嘯鈦괔点㓾왛䯽煆걙ᇬڄ켣ﻑ鬇鈧̓菭꪿䝩巂ᦖ肶睹軐썾몼Ⲻ뭈㮨눗✬ꯣ쳰跸ď煎ӫ◁ಟ遒┤僨⽨΅森玼ᣎ庎㞪胟⻰ᘂ뇄뛜匐漻蝹划ꦤⓘ䭹ꩂį늩ଡ଼ⲑᓥ㔿맒㠱コ钬ꚡ伐覙귱ᚢ쟖Յ⯠匫恤쩸懅຿⯃聻╭禁ᴨΌ릛蚱䈯蕞؁䚃䥓ꂻ͗ꠁ㏙垐锚쾎習噷䦤緱斥ꇚ⡯Ꝁ낯꺤᧎ꎭꂘ၍洭눢셟쵩봤햰ꦦ챔揈풞蕞쏢망Ͽᶃ㾷ꌄ쐬আ㈍娗碹䢛Ἠ羝䕞앮훤비翇Ɨ害뱠눶酉耔溃氇⠧꫙蓮蕓푢鵐ⱞ澈ǿ楴⭥䖅쇳糹䉄䌵ⶨ玟燮줻⌿촟㵴谝ꃑ뙩閕듞揎ᱮ䵕捽蔯ᴳ暏몘ꛃ忕ꌖ砥돬ԣ荞工聿鎏ꍂꤚ쑭Ğ睊芫㟜ꏽ䑚ߩ걮㦞䯒δസ婎恲ྼლ피廳힔岼㇥ﴹ쨧占옧꺨뷗ퟐ橨뜶쯘銘頿唴笴⛵⁺묉ኹ䒇嗣㠨⹯ׯ뻘参ਓԗ킿ᯏຶ憖䩃拁惦湳ᣠ▤멒Ĕ俛執럽覲ጿ측踪ᰦ迤岏ྺ饇疧縦ꇿ⸱ૌ姂그ᰇ젰ꅱ鬾̊恫鴸羕뇹㜯顨틝쇭⺳낷쨰瑯萻ᾀ茘挑늶기킖ܺ빁沤虐듇๪춱⮔蓑㽔̬ểങರĩ裗놳䝋◠Ꞇ䘂ルஉⳫ쉂釙䷞ᾨƂⴄ޴箑锉쵨笗ꧾ궯㲵봚⦇疑∮ἢ䑲ナ㬶ꍩඪ抖㥱퓵⫊輼㓧䑣뺦ឋ휉叨ோ嚮嫯뺖቏㱞㭣膦ᅦ⃮攡ė摽읞섬ꛯ瓁氵霜䬯በ핆葵ᔅㅪ腻쟰䍒粷쁘❻䃝Ǆ藱ֻ巵㪃櫿㠳큮觶팀䦑ᢑ쁍遃驪콅ꛯ᜹붒౓⌁꽠鈴쿒읡ゟ℮霫斶㴛ꪼ鉧赽櫷탈竿͠"
;const 伿:I=99;const 佳:C=5;const 产:C=8;const 侭:C=13;const 僥:[C;佳]=[2,3,4,8,13];const 儴:[M;侭]=[3,1,3,2,1,2,2,1,3,2,1,2,2];#[derive(Clone,Copy)]enum Type{僿,Guard,儉,僂,僃,}#[derive(Clone,Copy)]enum
亦{儜,儝,儞,儚,儛,}impl 亦{fn of(丗:M)->亦{match 丗{0..=6=>亦::儜,7..=8=>亦::儝,9..=12=>亦::儞,13..=20=>亦::儚,_=>亦::儛,}}}#[derive(Clone,Copy)]enum 伕{僢,儬,儭,儊,}#[derive(Clone,Copy,PartialEq)]enum
乚{了,倖,倗,倬,倭,倉,倊,倮,}impl 乚{const 侥:[乚;产]=[乚::了,乚::倖,乚::倗,乚::倬,乚::倭,乚::倉,乚::倊,乚::倮,];}struct 佀{俿:Type,丆:I,主:亦,下:伕,亩:I,偙:I,傀:I,傭:I,d:I,俕:I,偿:O,來:I,值:I,}impl
佀{fn 俚(&self)->[M;侭]{let 一=self;let u=M::from;[一.俿 as M,u(一.丆.clamp(1,2)-1),一.主 as M,一.下 as M,u(一.亩.min(1)),u(一.偙.min(2)),u(一.傀.min(2)),u(一.傭.min(1)),u(一.d.min(4)),u(一.俕.min(3)),M::from(一.偿),u(一.來.min(2)),u(一.值.min(2)),]}fn
code(&self,享:C)->M{兌(&self.俚(),享)}}fn 兌(俚:&[M;侭],享:C)->M{俚.iter().zip(儴).take(僥[享.min(佳-1)]).fold(0,|任,(&v,亄)|任<<亄|v)}struct 佇{丂:C,d:[I;Q],乮:G,guard:G,主:亦,kill:O,下:F,}impl
佇{fn new(l:&J)->佇{let 丂=l.両();let 丮=1-丂;let 串=l.map().valid;let mut d=[伿;Q];let mut 乊=l.丐(丮);let mut 亡=乊;for 丁 in 亡.iter(){d[丁]=0;}let mut 丟=0u8;while!亡.is_empty()&&丟<伿-1{丟+=1;亡=(亡.不()&串).丕(乊);for
丁 in 亡.iter(){d[丁]=丟;}乊|=亡;}let 乮=乮(l,丂);let mut 仉=G::T;for 丁 in 乮.iter(){if d[丁]<=3{仉.set(丁);}}仉|=仉.不();let 养=传(l,丂,true,U[丮])<=l.下(丂)||{let 东=传(l,丮,true,U[丂]);东!=仄&&东<=l.下(丮)+l.丣(丮)};佇{丂,d,乮,guard:仉,主:亦::of(l.乧()),kill:养,下:l.下(丂),}}fn
丙(&self,丁:C)->I{self.d.get(丁).copied().unwrap_or(伿)}fn 兮(&self)->伕{if self.kill{伕::僢}else if self.下<40{伕::儬}else if self.下<80{伕::儭}else{伕::儊}}fn key(&self,l:&J,丁:C)->P<佀>{let
一=self;let 丆=l.亥(丁)?;if!l.丈(一.丂).test(丁){return None;}let 丮=1-一.丂;let 七=G::丁(丁);let 丸=七.不();let 侎=l.丈(0)|l.丈(1);let 丫=(丸&l.map().valid).丕(l.丐(0)).丕(l.丐(1)).丕(侎);let
亿=(七|丸)|(七|丸).不();let 业=|乖:G|I::try_from(乖.count()).unwrap_or(I::MAX);let d=一.丙(丁);let 來=业(丫);let 俿=if d<=1{Type::僿}else if 一.guard.test(丁){Type::Guard}else
if d<=3{Type::儉}else if 來>0{Type::僂}else{Type::僃};let 俕=一.乮.iter().map(|j|l.map().丙(丁,j)).min().map_or(伿,|m|m.min(伿));let 兇=(丸&l.丐(丮))&l.乍(一.丂,丆.clamp(1,3));Some(佀{俿,丆,主:一.主,下:一.兮(),亩:I::from(!兇.is_empty()),偙:业(l.丈(丮)&亿),傀:业(l.丈(一.丂)&亿).saturating_sub(1),傭:业(l.乤()&l.丐(丮)&亿),d,俕,偿:一.乮.test(丁),來,值:业(丸
&l.丈(一.丂)),})}fn kind(&self,l:&J,上:C,丠:C)->乚{let 一=self;if 上==丠{return 乚::倮;}if l.丐(1-一.丂).test(丠){return 乚::了;}let 丛=l.丐(一.丂).test(丠);let(兕,份)=(一.丙(上),一.丙(丠));match(份.cmp(&兕),丛){(std::cmp::Ordering::Less,false)=>乚::倖,(std::cmp::Ordering::Less,true)=>乚::倗,(std::cmp::Ordering::Equal,false)=>乚::倬,(std
::cmp::Ordering::Equal,true)=>乚::倭,(std::cmp::Ordering::Greater,false)=>乚::倉,(std::cmp::Ordering::Greater,true)=>乚::倊,}}}fn 乮(l:&J,丂:C)->G{let 丄=l.丄(丂);let
仦=G::丁(U[丂]);let mut 万=G::T;for v in 丄.iter(){if v==U[丂]{continue;}let 乱=丄.丕(G::丁(v));let mut 乢=仦&乱;loop{let 丅=(乢|乢.不())&乱;if 丅==乢{break;}乢=丅;}if 乢.count()+1<丄.count(){万.set(v);}}万}#[derive(Default)]struct
仃{偰:[K<(M,[I;产])>;佳],}impl 仃{fn 兜()->&'static 仃{static 償:OnceLock<仃> =OnceLock::new();償.get_or_init(||仃::decode(儠).unwrap_or_default())}fn 伲(&self,乨:&佀)->[I;产]{for
享 in(0..佳).rev(){let 任=乨.code(享);let 丆=&self.偰[享];if let Ok(临)=丆.binary_search_by_key(&任,|&(c,_)|c){return 丆[临].1;}}[0;产]}fn from_bytes(书:&[I])->Result<仃,乙>{let
mut 临=0;let mut 傦=仃::default();for(享,丆)in 傦.偰.iter_mut().enumerate(){let 业=傳(书,&mut 临)?;let mut 任=0u32;for i in 0..业{let 以=傳(书,&mut 临)?;if i>0&&以==0{return
Err(format!("level {}: keys are not in increasing order",享));}任=任.checked_add(以).ok_or_else(||format!("level {}: a key's code overflows",享))?;let 乗=临+产-1;let
伧:&[I]=书.get(临..乗).ok_or("the table ends inside an entry")?;let 伶:M=伧.iter().map(|&q|M::from(q)).sum();let 亇=255u32.checked_sub(伶).ok_or_else(||format!("level {}: probabilities over 255",享))?;let
mut p=[0u8;产];p[..产-1].copy_from_slice(伧);p[产-1]=亇 as I;临=乗;丆.push((任,p));}}if 临!=书.len(){return Err(format!("{} bytes after the table",书.len()-临));}Ok(傦)}fn
decode(侒:&str)->Result<仃,乙>{if 侒.is_empty(){return Ok(仃::default());}let 书=凍(侒).ok_or("the table is not packed text")?;仃::from_bytes(&书)}}fn 傳(书:&[I],临:&mut
usize)->Result<M,乙>{let mut 丩=0u32;for 傕 in(0..35).step_by(7){let 偆=*书.get(*临).ok_or("the table ends inside a number")?;*临+=1;let 伌=M::from(偆&0x7f);if
傕==28&&伌>0xf{return Err("a number of the table is too large".to_string());}丩|=伌<<傕;if 偆&0x80==0{return Ok(丩);}}Err("a number of the table is too long".to_string())}fn
伲(乨:&佀)->[I;产]{仃::兜().伲(乨)}fn 冂(p:&[I;产])->K<乚>{if p.iter().all(|&q|q==0){return K::new();}let mut 丹=乚::侥;丹.sort_by(|a,b|{p[*b as C].cmp(&p[*a as C]).then((*a
as C).cmp(&(*b as C)))});丹.to_vec()}const 僀:亅=45.0;const 僌:亅=800.0;const 倰:亅=1.0;const 儑:亅=0.6;fn 严(乆:乫,丗:M)->乭{if let Some(亙)=std::env::var("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return
乭{乩:None,乎:None,乞:None,亙,};}let 俻=if 丗==1{倰.min(10.0)}else{倰};let 伴=(俽()*俻).min(100.0);let 冋=if 丗==1{僌}else{僀};let 九=Duration::from_secs_f64(冋/1000.0*伴);let
乞=倏.map(|_|{let 伴=俽().min(100.0);乆+Duration::from_secs_f64(僆/1000.0*伴)});乭{乩:Some(乆+九.mul_f64(儑)),乎:Some(乆+九),乞,亙:Z::MAX,}}const 僻:C=9;const 僷:仟=仟{且:3,丣:1,下:1,丶:2,乮:2,佥:2,丰:6,伓:1,丵:0,伞:false,丹:僼,};const
儀:M=0;const 僼:亞=亞::侮{亩:8};const 倦:I=I::MAX;const 値:F=2;const 倥:F=18;const 倣:F=0;const 僺:C=32;const 傻:O=false;const 傼:Settings1=Settings1{俴:3,俳:1,俍:4,仧:2,俗:2,侃:2,俺:true,reserve:true,俘:true,乽:仢::井,fill:true,买:个{侙:倦,伡:値,例:倥,佹:倣,..个::仸},};fn
乏()->云{if 傻{return 云::new(亶::佫(傼),K::new(),个::仸);}冔(僺)}fn 冔(亄:C)->云{let 亾=亶::佅{丱:僻,亄,举:僷,侗:儀,};let 为=儍.iter().map(|&买|个{侙:倦,伡:値,例:倥,佹:倣,..买}).collect();云::new(亾,为,个::仸)}fn
main(){let 冶=io::stdin();let 冷=io::stdout();if let Err(仿)=军(&严,乏(),冶.lock(),冷.lock()){eprintln!("plan: {}",仿);std::process::exit(1);}}const 儣:&str="CG_TIME_SCALE";fn
俽()->亅{冖(std::env::var(儣).ok().as_deref())}fn 冖(丩:P<&str>)->亅{丩.and_then(|亱|亱.trim().parse::<亅>().ok()).filter(|伴|伴.is_finite()&&*伴>0.0).unwrap_or(1.0)}const
倆:C=127;const 侦:C=64;const 傾:M=63172;fn 典(c:M)->O{(0x100..0xFFF0).contains(&c)&&!(0xD800..0xE000).contains(&c)&&c!=0x2028&&c!=0x2029&&c!=0xFEFF&&!(0xFDD0..0xFDF0).contains(&c)&&!(0x202A..=0x202E).contains(&c)&&!(0x2066..=0x2069).contains(&c)}fn
凍(侒:&str)->P<K<I>>{let mut 乡=vec![M::MAX;0x10000];let mut 丅=0;for c in 0..0x10000u32{if 典(c){乡[c as C]=丅;丅+=1;}}let 佾:K<char> =侒.chars().collect();if 佾.is_empty()||!佾.len().is_multiple_of(侦){return
None;}let mut 书=K::with_capacity(佾.len()/侦*倆);for block in 佾.chunks(侦){let mut 伇=[0u32;32];for&c in block{let 偗=*乡.get(c as C)?;if 偗==M::MAX{return None;}let
mut 俈=Z::from(偗);for 付 in 伇.iter_mut().rev(){let v=Z::from(*付)*Z::from(傾)+俈;*付=v as M;俈=v>>32;}if 俈!=0{return None;}}if 伇[0]>>24!=0{return None;}for(i,付)in
伇.iter().enumerate(){let 偲=付.to_be_bytes();书.extend_from_slice(if i==0{&偲[1..]}else{&偲});}}let 佗=M::from_le_bytes([书[0],书[1],书[2],书[3]])as C;let 乗=佗.checked_add(4)?;if
乗>书.len()||书.len()-乗>=倆||书[乗..].iter().any(|&b|b!=0){return None;}书.truncate(乗);书.drain(..4);Some(书)}const _:()=assert!(僊==16);const 僊:C=16;const 僄:亅=0.4;const
僱:I=4;#[derive(Clone,Copy)]struct 仹{丵:G,偌:G,余:G,}impl 仹{fn of(l:&J)->仹{let(a,低)=傅(l,U[0]);let(b,侂)=傅(l,U[1]);let 乵=a[U[1]];let 冁=低[U[1]];let mut 之=仹{丵:G::T,偌:G::T,余:G::T,};for
丁 in l.map().valid.iter(){if 低[丁]==I::MAX||侂[丁]==I::MAX{continue;}if 低[丁].abs_diff(侂[丁])<=1{之.偌.set(丁);}if 低[丁].abs_diff(侂[丁])<=僱{之.余.set(丁);}let 冐=佪::from(低[丁])+佪::from(侂[丁])==佪::from(冁);if
乵>0.0&&冐&&丁!=U[0]&&丁!=U[1]&&a[丁]*b[丁]/乵>=僄{之.丵.set(丁);}}之}fn 伉(&self)->G{self.丵&self.余}}fn 冹(l:&J,冴:G)->[I;Q]{let 串=l.map().valid;let mut 万=[I::MAX;Q];let
mut 乢=冴&串;let mut 亡=乢;let mut 丟=0u8;while!亡.is_empty(){for 丁 in 亡.iter(){万[丁]=丟;}let 丅=(亡.不()&串).丕(乢);乢|=丅;亡=丅;丟=丟.saturating_add(1);}万}fn 傅(l:&J,上:C)->([亅;Q],[I;Q]){let
乌=冹(l,G::丁(上));let mut 丹:K<C> =l.map().valid.iter().filter(|&c|乌[c]!=I::MAX).collect();丹.sort_by_key(|&c|乌[c]);let mut 业=[0.0;Q];业[上]=1.0;for 丁 in 丹{if
丁==上{continue;}let 乷=G::丁(丁).不()&l.map().valid;业[丁]=乷.iter().filter(|&n|乌[n]!=I::MAX&&乌[n]+1==乌[丁]).map(|n|业[n]).sum();}(业,乌)}const Y:C=12;const Q:C=Y*Y;const
亨:C=4*Y;const 仂:Z=(1<<亨)-1;const 佭:Z=1|1<<12|1<<24|1<<36;const 侩:Z=佭<<11;const 倨:Z=(1<<Y)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Z;3]);impl G{const
T:G=G([0;3]);const 侥:G=G([仂;3]);#[inline]fn 丁(丁:C)->G{let mut 乖=G::T;乖.set(丁);乖}#[inline]fn test(self,丁:C)->O{(self.0[丁/亨]>>(丁%亨))&1!=0}#[inline]fn set(&mut
self,丁:C){self.0[丁/亨]|=1<<(丁%亨);}#[inline]fn clear(&mut self,丁:C){self.0[丁/亨]&=!(1<<(丁%亨));}#[inline]fn is_empty(self)->O{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
佧(self)->[Z;3]{self.0}#[inline]fn count(self)->M{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 丕(self,乔:G)->G{G([self.0[0]&!乔.0[0],self.0[1]&!乔.0[1],self.0[2]&!乔.0[2],])}#[inline]fn
iter(self)->侧{侧{伇:self.0,临:0,}}#[inline]fn 供(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&倨)<<(亨-Y)),(b>>Y)|((c&倨)<<(亨-Y)),c>>Y,])}#[inline]fn 侚(self)->G{let[a,b,c]=self.0;G([(a<<Y)&仂,((b<<Y)&仂)|(a>>(亨-Y)),((c<<Y)&仂)|(b>>(亨-Y)),])}#[inline]fn
傖(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侩&仂,(b>>1)&!侩&仂,(c>>1)&!侩&仂,])}#[inline]fn 傗(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佭&仂,(b<<1)&!佭&仂,(c<<1)&!佭&仂,])}#[inline]fn
不(self)->G{let 一=self;一.供()|一.侚()|一.傖()|一.傗()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,乔:G)->G{G([self.0[0]&乔.0[0],self.0[1]&乔.0[1],self.0[2]&乔.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,乔:G)->G{G([self.0[0]|乔.0[0],self.0[1]|乔.0[1],self.0[2]|乔.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,乔:G){*self=*self|乔;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::侥.丕(self)}}struct 侧{伇:[Z;3],临:C,}impl Iterator for 侧{type Item=C;#[inline]fn
next(&mut self)->P<C>{let 一=self;while 一.临<3{let 付=一.伇[一.临];if 付!=0{一.伇[一.临]=付&(付-1);return Some(一.临*亨+付.trailing_zeros()as C);}一.临+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{亏{丌:M,x:I,y:I},么{丆:I,x:I,y:I},仐{x:I,y:I},亝{x:I,y:I},}impl L{fn 准(&self)->乙{match*self{L::亏{丌,x,y}=>format!("MOVE {} {x} {y}",丌),L::么{丆,x,y}=>format!("TRAIN {} {x} {y}",丆),L::仐{x,y}=>format!("BUILD MINE {x} {y}"),L::亝{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
儹(三:&[L])->乙{if 三.is_empty(){return "WAIT".to_string();}let mut line=乙::with_capacity(16*三.len());for(丏,世)in 三.iter().enumerate(){if 丏>0{line.push(';');}line.push_str(&世.准());}line}#[derive(Clone,Copy,PartialEq,Default)]enum
仁{倹,凙,儵,#[default]侨,}impl 仁{fn 人(self)->I{match self{仁::倹=>1,_=>3,}}fn 佻(self)->O{matches!(self,仁::儵|仁::侨)}fn 伝(self)->O{self==仁::侨}}const 亵:I=I::MAX;struct
仒{乻:G,valid:G,久:G,丙:Box<[I]>,不:[[[I;4];Q];2],}thread_local!{static 僣:RefCell<P<Arc<仒>>> =const{RefCell::new(None)};}impl 仒{fn 冰(乻:G,久:G)->Arc<仒>{僣.with(|亇|{let
mut 亇=亇.borrow_mut();if let Some(丬)=亇.as_ref(){if 丬.乻==乻&&丬.久==久{return Arc::clone(丬);}}let 丬=Arc::new(仒::build(乻,久));*亇=Some(Arc::clone(&丬));丬})}fn build(乻:G,久:G)->仒{let
串=!乻;const 儒:[[(佩,佩);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 不=[[[亵;4];Q];2];for(丂,乂)in 儒.iter().enumerate(){for 丁 in
串.iter(){let(x,y)=((丁%Y)as 佩,(丁/Y)as 佩);let mut 业=0;for&(兗,兘)in 乂{let(偺,偻)=(x+兗,y+兘);if(0..Y as 佩).contains(&偺)&&(0..Y as 佩).contains(&偻){let 丅=偻 as C*Y+偺
as C;if 串.test(丅){不[丂][丁][业]=丅 as I;业+=1;}}}}}let mut 丙=vec![亵;Q*Q].into_boxed_slice();let mut 俬=[0u8;Q];for 上 in 串.iter(){let 些=&mut 丙[上*Q..(上+1)*Q];些[上]=0;俬[0]=上
as I;let(mut 伧,mut 俹)=(0,1);while 伧<俹{let 丁=俬[伧]as C;伧+=1;for&丅 in&不[0][丁]{if 丅!=亵&&些[丅 as C]==亵{些[丅 as C]=些[丁]+1;俬[俹]=丅;俹+=1;}}}}仒{乻,valid:串,久,丙,不,}}#[inline]fn
丙(&self,上:C,丠:C)->I{self.丙[上*Q+丠]}}const 僯:M=100;const 亳:F=15;const 優:[F;3]=[1,4,20];const U:[C;2]=[0,Q-1];#[derive(Clone,Copy,PartialEq)]enum 亐{亷(C),倐,}enum
了{侷,侳,侴,}#[derive(Clone)]struct J{map:Arc<仒>,义:仁,丛:[G;2],丄:[G;2],乃:G,亃:G,丈:[G;2],丆:[G;3],仫:G,亲:[M;Q],下:[F;2],丣:[F;2],両:C,乧:M,伯:M,两:P<亐>,伈:O,}fn 健(mut 亁:G,丛:G)->G{loop{let
丅=(亁|亁.不())&丛;if 丅==亁{return 亁;}亁=丅;}}fn 京(丛:G,仦:C)->G{if!丛.test(仦){return G::T;}let mut 亁=G::丁(仦);loop{let 丅=(亁|亁.不())&丛;if 丅==亁{return 亁;}亁=丅;}}impl
J{fn 両(&self)->C{self.両}fn 乧(&self)->M{self.乧}fn 两(&self)->P<亐>{self.两}fn 义(&self)->仁{self.义}fn 伮(&self,丂:C)->F{let 一=self;let 丈=一.丈[丂];一.下[丂]+10*F::from((丈&一.丆[0]).count())+20*F::from((丈&一.丆[1]).count())+30*F::from((丈&一.丆[2]).count())}fn
下(&self,丂:C)->F{self.下[丂]}fn 丣(&self,丂:C)->F{self.丣[丂]}fn 倀(&self,丂:C)->C{self.丈[丂].count()as C}fn map(&self)->&仒{&self.map}fn 丐(&self,丂:C)->G{self.丛[丂]}fn
丄(&self,丂:C)->G{self.丄[丂]}fn 丈(&self,丂:C)->G{self.丈[丂]}fn 仏(&self,丁:C)->P<(M,I)>{let 一=self;(一.丈[0]|一.丈[1]).test(丁).then(||(一.亲[丁],一.俣(丁)))}fn 予(&self)->G{self.丈[self.両]&self.仫}fn
乄(&self)->G{self.乃}fn 乤(&self)->G{self.亃}fn 亥(&self,丁:C)->P<I>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.俣(丁))}fn 亲(&self,丁:C)->P<M>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.亲[丁])}fn
况(&mut self,丂:C){let 一=self;if 一.伈{debug_assert_eq!(一.丄,[京(一.丛[0],U[0]),京(一.丛[1],U[1])]);}else{一.丄=[京(一.丛[0],U[0]),京(一.丛[1],U[1])];一.伈=true;}let 児=一.丈[丂].丕(一.丄[丂]);一.修(児);一.偐();一.下[丂]+=一.丣[丂];if
一.下[丂]<0{一.下[丂]=0;一.修(一.丈[丂]);}一.仫|=一.丈[丂];}fn 偐(&mut self){let 一=self;for 丂 in 0..2{let 丄=一.丄[丂];let 丈=丄&一.丈[丂];let mut 丣=F::from(丄.count())+4*F::from((丄&一.乃).count());for(丆,凎)in
優.iter().enumerate(){丣-=凎*F::from((丈&一.丆[丆]).count());}一.丣[丂]=丣;}}fn 伤(&mut self){let 一=self;if 一.两.is_some(){return;}if 一.両==1{if 一.乧>=僯{一.两=Some(match
一.伮(0).cmp(&一.伮(1)){std::cmp::Ordering::Greater=>亐::亷(0),std::cmp::Ordering::Less=>亐::亷(1),std::cmp::Ordering::Equal=>亐::倐,});return;}一.乧+=1;}一.両=1-一.両;一.况(一.両);}fn
侔(&mut self,三:&[L]){let 一=self;if 一.两.is_some(){return;}let 俛=一.伯;for&世 in 三{if 一.兖(世,俛){continue;}一.乑(世);if 一.两.is_some(){return;}}一.伤();}fn 兖(&self,世:L,俛:M)->O{let
一=self;match 世{L::亏{丌,x,y}=>{一.伟(x,y).is_none()||丌>=俛||一.偝(一.両,丌).is_none()}L::么{丆,x,y}=>{一.伟(x,y).is_none()||丆==0||丆>一.义.人()}L::仐{x,y}|L::亝{x,y}=>{一.伟(x,y).is_none()}}}#[inline]fn
伟(&self,x:I,y:I)->P<C>{let(x,y)=(C::from(x),C::from(y));(x<Y&&y<Y&&!self.map.乻.test(y*Y+x)).then_some(y*Y+x)}fn 偝(&self,丂:C,丌:M)->P<C>{self.丈[丂].iter().find(|&丁|self.亲[丁]==丌)}#[inline]fn
俣(&self,丁:C)->I{if self.丆[0].test(丁){1}else if self.丆[1].test(丁){2}else{3}}fn 兀(&self,亊:C)->G{let 乤=self.亃&self.丛[亊];let 丄=self.丄[亊];乤|(丄&(丄&乤).不())}fn
乍(&self,丂:C,丆:I)->G{let 一=self;debug_assert!((1..=3).contains(&丆),"unit level {} is not 1 to 3",丆);let 亊=1-丂;let 丈=一.丈[0]|一.丈[1];let 兝=一.仾();let 凋=match
丆{1 if 一.义==仁::倹=>一.丆[1]|一.丆[2],1=>丈,2=>一.丆[1]|一.丆[2],_=>G::T,};let 乍=兝|一.丛[亊].丕(凋);if 丆<3{乍.丕(一.兀(亊))}else{乍}}fn 们(&self,丂:C)->G{self.丄[丂]|self.丄[丂].不()}fn
仾(&self)->G{let 一=self;let 丈=一.丈[0]|一.丈[1];let 兵=G::丁(U[0])|G::丁(U[1]);一.map.valid.丕(丈|一.乃|一.亃|兵)}fn 乑(&mut self,世:L)->O{let 一=self;if 一.两.is_some(){return
false;}let 丂=一.両;let 仺=match 世{L::么{丆,x,y}=>一.侟(丂,丆,x,y),L::亏{丌,x,y}=>一.冊(丂,丌,x,y),L::仐{x,y}=>一.build(丂,true,x,y),L::亝{x,y}=>一.build(丂,false,x,y),};let
Some(仺)=仺 else{return false;};match 仺{了::侷=>{}了::侳 if 一.伈=>{一.丄[丂]=健(一.丄[丂],一.丛[丂]);}了::侴 if 一.伈=>{一.丄[丂]=健(一.丄[丂],一.丛[丂]);一.丄[1-丂]=京(一.丛[1-丂],U[1-丂]);}了::侳=>一.丄[丂]=京(一.丛[丂],U[丂]),了::侴=>{一.丄=[京(一.丛[0],U[0]),京(一.丛[1],U[1])];}}debug_assert!(!一.伈||一.丄==[京(一.丛[0],U[0]),京(一.丛[1],U[1])]);一.偐();if!一.丛[0].test
(U[0]){一.两=Some(亐::亷(1));}else if!一.丛[1].test(U[1]){一.两=Some(亐::亷(0));}true}fn 修(&mut self,且:G){let 一=self;一.丈[0]=一.丈[0].丕(且);一.丈[1]=一.丈[1].丕(且);for 丆
in&mut 一.丆{*丆=丆.丕(且);}一.仫=一.仫.丕(且);}fn 傧(&mut self,丂:C,丁:C)->了{let 一=self;一.修(G::丁(丁));一.乃.clear(丁);一.亃.clear(丁);let 亊=1-丂;if 一.丛[亊].test(丁){一.丛[亊].clear(丁);一.丛[丂].set(丁);了::侴}else
if 一.丛[丂].test(丁){了::侷}else{一.丛[丂].set(丁);了::侳}}fn 侟(&mut self,丂:C,丆:I,x:I,y:I)->P<了>{let 一=self;if 丆==0||丆>一.义.人(){return None;}let 丁=一.伟(x,y)?;let 专=10*F::from(丆);if
一.下[丂]<专||!一.们(丂).test(丁)||!一.乍(丂,丆).test(丁){return None;}let 仺=一.傧(丂,丁);一.傆(丂,丆,丁,一.伯);一.伯=一.伯.saturating_add(1);一.下[丂]-=专;Some(仺)}fn 傆(&mut self,丂:C,丆:I,丁:C,丌:M){self.丈[丂].set(丁);self.丆[C::from(丆)-1].set(丁);self.亲[丁]=丌;}fn
冊(&mut self,丂:C,丌:M,x:I,y:I)->P<了>{let 一=self;let 丒=一.伟(x,y)?;let 上=一.偝(丂,丌)?;if!一.仫.test(上){return None;}let 丆=一.俣(上);let 丯=一.乍(丂,丆);let 乷=一.map.不[丂][上];if
乷.contains(&(丒 as I))&&!丯.test(丒){return None;}let mut 与=一.map.丙(上,丒);let mut 佐=None;for&丅 in 乷.iter().take_while(|&&丅|丅!=亵){let 丅=C::from(丅);let 丙=一.map.丙(丅,丒);if
丙<与&&丯.test(丅){与=丙;佐=Some(丅);}}let 佐=佐?;let 仺=一.傧(丂,佐);一.丈[丂].clear(上);一.丆[C::from(丆)-1].clear(上);一.仫.clear(上);一.傆(丂,丆,佐,丌);Some(仺)}fn build(&mut self,丂:C,乃:O,x:I,y:I)->P<了>{let
一=self;let 俀=if 乃{一.义.佻()}else{一.义.伝()};let 丁=一.伟(x,y)?;let 冑=一.map.久.test(丁);if!俀||一.下[丂]<亳||冑!=乃||!一.丛[丂].test(丁)||!一.们(丂).test(丁)||!一.仾().test(丁){return
None;}if 乃{一.乃.set(丁);}else{一.亃.set(丁);}一.下[丂]-=亳;Some(了::侷)}}const 僪:F=1000000000;const 侱:F=0;const 僲:F=1;const 儤:F=2;impl J{fn read(伩:&str,丗:&str,义:仁,乧:M,)->Result<J,乙>{let
mut 久=K::new();let mut 乓=伩.lines();let 业=俒(&mut 乓,"mine spot count")?;for _ in 0..业{let[x,y]=仚(估(&mut 乓,"a mine spot")?,"a mine spot")?;久.push((侁(x)?,侁(y)?));}做(乓,"the initial input")?;let
mut 乓=丗.lines();let mut 保=[0i64;4];for(丩,乶)in 保.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[俪]=仚(估(&mut 乓,乶)?,乶)?;if 俪.abs()>僪{return
Err(format!("{}: {} is out of range",乶,俪));}*丩=俪;}let mut 乻=G::T;let mut 且=[G::T;2];let mut 丄=[G::T;2];for y in 0..Y{let 些=估(&mut 乓,"a map row")?.trim();if
些.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,些));}for(x,佡)in 些.bytes().enumerate(){let 丁=y*Y+x;match 佡{b'#'=>乻.set(丁),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
事=C::from(佡==b'X'||佡==b'x');且[事].set(丁);if 佡.is_ascii_uppercase(){丄[事].set(丁);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佡 as char))}}}}let
元=俒(&mut 乓,"building count")?;let mut 亟=K::new();for _ in 0..元{let 仚=仚(估(&mut 乓,"a building")?,"a building")?;亟.push(仚);}let 倀=俒(&mut 乓,"unit count")?;let
mut 丈=K::new();for _ in 0..倀{let 仚=仚(估(&mut 乓,"a unit")?,"a unit")?;丈.push(仚);}做(乓,"the turn's input")?;let 傁=亟.iter().find(|偅|偅[0]==0&&偅[1]==侱).ok_or("the bot's own HQ is not among the buildings")?;let
偩=俉(傁[2],傁[3],乻)?;let 丂=U.iter().position(|&仦|仦==偩).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",偩))?;let mut 傘=G::T;for(x,y)in 久{if
乻.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}傘.set(y*Y+x);}let 侾=|事:C|if 事==0{丂}else{1-丂};let mut l=J{map:仒::冰(乻,傘),义,丛:[G::T;2],丄:[G::T;2],乃:G::T,亃:G::T,丈:[G::T;2],丆:[G::T;3],仫:G::T,亲:[0;Q],下:[0;2],丣:[0;2],両:丂,乧,伯:1,两:None,伈:false,};for
事 in 0..2{let 亽=侾(事);l.丛[亽]=且[事];l.丄[亽]=丄[事];l.下[亽]=保[2*事];l.丣[亽]=保[2*事+1];}let mut 侎=G::T;for[亽,乸,x,y]in 亟{let 事=傍(亽)?;let 丁=俉(x,y,乻)?;if!且[事].test(丁){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 侎.test(丁){return Err(format!("two buildings at ({x}, {y})"));}侎.set(丁);match 乸{侱
if 丁==U[侾(事)]=>{}侱=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}僲=>l.乃.set(丁),儤=>l.亃.set(丁),_=>return Err(format!("unknown building type {}",乸)),}}let
mut 乊=G::T;let mut 侍=0u32;for[亽,丌,丆,x,y]in 丈{let 事=傍(亽)?;let 丁=俉(x,y,乻)?;if!且[事].test(丁){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
乊.test(丁){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&丆){return Err(format!("unit level {} is not 1, 2 or 3",丆));}let 丌=M::try_from(丌).map_err(|_|format!("unit id {} is out of range",丌))?;if
乊.iter().any(|乔|l.亲[乔]==丌){return Err(format!("two units have id {}",丌));}乊.set(丁);l.丈[侾(事)].set(丁);l.丆[丆 as C-1].set(丁);l.亲[丁]=丌;侍=侍.max(丌);}if!乊.is_empty(){l.伯=侍.checked_add(1).ok_or_else(||format!("unit id {} is out of range",侍))?;}l.仫=l.丈[丂];l.伈=l.丄==[京(l.丛[0],U[0]),京(l.丛[1],U[1])];Ok(l)}}fn
估<'a>(乓:&mut Lines<'a>,乶:&str)->Result<&'a str,乙>{乓.next().ok_or_else(||format!("the text ends before {}",乶))}fn 做(mut 乓:Lines<'_>,乶:&str)->Result<(),乙>{match
乓.find(|line|!line.trim().is_empty()){Some(line)=>Err(format!("extra text after the end of {}: {line:?}",乶)),None=>Ok(()),}}fn 仚<const N:C>(line:&str,乶:&str)->Result<[F;N],乙>{let
mut 佧=line.split_whitespace();let mut 傲=[0i64;N];for 丩 in&mut 傲{let 伻=佧.next().ok_or_else(||format!("{}: expected {N} numbers in {line:?}",乶))?;*丩=伻.parse().map_err(|_|format!("{}: {:?} is not an integer",乶,伻))?;}if
佧.next().is_some(){return Err(format!("{}: expected {N} numbers in {line:?}",乶));}Ok(傲)}fn 俒(乓:&mut Lines<'_>,乶:&str)->Result<C,乙>{let[业]=仚(估(乓,乶)?,乶)?;C::try_from(业).ok().filter(|&业|业<=Q).ok_or_else(||format!("{}: {} is out of range",乶,业))}fn
侁(丩:F)->Result<C,乙>{C::try_from(丩).ok().filter(|&丩|丩<Y).ok_or_else(||format!("coordinate {} is off the map",丩))}fn 俉(x:F,y:F,乻:G)->Result<C,乙>{let 丁=侁(y)?*Y+侁(x)?;if
乻.test(丁){return Err(format!("({x}, {y}) is a void cell"));}Ok(丁)}fn 傍(亽:F)->Result<C,乙>{match 亽{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亽)),}}#[derive(Clone,Copy,PartialEq)]enum
仢{井,倅,}#[derive(Clone,Copy)]struct Settings1{俴:I,俳:I,俍:F,仧:F,俗:C,侃:I,俺:O,reserve:O,俘:O,乽:仢,fill:O,买:个,}impl Settings1{const DEFAULT:Settings1=Settings1{俴:3,俳:1,俍:4,仧:2,俗:2,侃:2,俺:true,reserve:true,俘:true,乽:仢::井,fill:true,买:个::仸,};}const
侽:F=1000;const 侼:F=10;fn 倂(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俫(l:&mut J,世:L,万:&mut Vec<L>)->O{let 仅=l.乑(世);if 仅{万.push(世);}仅}fn 俸(l:&mut J,上:C,丠:C,万:&mut
Vec<L>)->O{let Some((丌,_))=l.仏(上)else{return false;};let(x,y)=倂(丠);俫(l,L::亏{丌,x,y},万)}fn 冿(l:&J,之:&仹,乐:&Settings1,严:C,)->K<C>{let 七=l.両();let 並=丽(l,l.丐(七));let
东=丽(l,l.丐(1-七));let 亻=l.map().valid.丕(l.丐(0)|l.丐(1));let 傋=|c:C|並[c]!=I::MAX&&东[c]!=I::MAX;let mut 丵:K<C> =之.伉().丕(l.丐(七)).iter().filter(|&c|傋(c)).collect();丵.sort_by_key(|&c|(並[c],c));let
mut 乒:K<C> =亻.iter().filter(|&c|傋(c)&&並[c].abs_diff(东[c])<=乐.俳).collect();乒.sort_by_key(|&c|(並[c].abs_diff(东[c]),並[c],c));let mut 万:K<C> =K::new();for
丁 in 丵.into_iter().chain(乒){if 万.len()>=严{break;}let 伀=万.iter().all(|&t|l.map().丙(t,丁)>=乐.俴);let 光=之.伉().test(丁);if!万.contains(&丁)&&(光||伀){万.push(丁);}}万}fn
其(专:&[K<F>])->K<C>{let n=专.len();let 偭=F::MAX/4;let mut u=vec![0i64;n+1];let mut v=vec![0i64;n+1];let mut p=vec![0usize;n+1];let mut 債=vec![0usize;n+1];for
i in 1..=n{p[0]=i;let mut 仗=0usize;let mut 佚=vec![偭;n+1];let mut 倁=vec![false;n+1];loop{倁[仗]=true;let 偫=p[仗];let mut 以=偭;let mut 何=0usize;for j in 1..=n{if!倁[j]{let
丼=专[偫-1][j-1]-u[偫]-v[j];if 丼<佚[j]{佚[j]=丼;債[j]=仗;}if 佚[j]<以{以=佚[j];何=j;}}}for j in 0..=n{if 倁[j]{u[p[j]]+=以;v[j]-=以;}else{佚[j]-=以;}}仗=何;if p[仗]==0{break;}}loop{let
何=債[仗];p[仗]=p[何];仗=何;if 仗==0{break;}}}let mut 万=vec![0usize;n];for j in 1..=n{if p[j]>0{万[p[j]-1]=j-1;}}万}#[derive(Clone,Copy)]enum 仵{佈(C),侻,}fn 于(l:&J)->G{let
七=l.両();(l.们(七)&l.乍(七,1)).丕(l.丐(七))}fn 写(l:&J,买:&个)->C{侠(l,买,乬::井).iter().filter(|c|matches!(c,L::么{..})).count()}fn 丨(丁:C,丫:G)->M{(G::丁(丁).不()&丫).count()}fn
偡(l:&J,乘:G,丒:C,佗:I)->K<[F;Q]>{let 串=l.map().valid;let mut 与=[F::MIN;Q];与[丒]=0;let mut 乿=vec![与];for _ in 0..佗{let mut 丅=与;for 丁 in 串.iter(){for n in(G::丁(丁).不()&串).iter(){if
与[n]>F::MIN{let 丩=与[n]+F::from(乘.test(n));if 丩>丅[丁]{丅[丁]=丩;}}}}与=丅;乿.push(与);}乿}fn 傄(l:&J,乿:&[[F;Q]],乘:G,上:C,k:C,)->G{let 串=l.map().valid;let mut 万=G::T;let
mut 丁=上;let mut k=k.min(乿.len()-1);while k>0&&乿[k][丁]>0{let Some(丅)=(G::丁(丁).不()&串).iter().filter(|&n|乿[k-1][n]>F::MIN).max_by_key(|&n|{(F::from(乘.test(n))+乿[k-1][n],std::cmp::Reverse(n),)})else{break;};if
乘.test(丅){万.set(丅);}丁=丅;k-=1;}万}fn 丗(l:&J,乐:&Settings1)->K<L>{let 七=l.両();let 之=仹::of(l);let mut 丑=l.clone();let mut 万=K::new();let 东=丽(l,l.丐(1-七));let
丈:K<C> =l.予().iter().collect();let 偣=(l.下(七)/侼).max(0)as C;let 什=match 乐.乽{仢::井=>写(l,&乐.买).min(偣),仢::倅=>偣,};let mut 佉:K<仵> =丈.iter().map(|&c|仵::佈(c)).collect();佉.extend(std::iter::repeat_n(仵::侻,什));let
亠=冿(l,&之,乐,佉.len()+乐.俗);let 凈=于(l);let 丵=之.伉();let n=佉.len().max(亠.len());let mut 专=vec![vec![0i64;n];n];for(些,&丒)in 亠.iter().enumerate(){for(位,仱)in 专[些].iter_mut().enumerate(){let
Some(&儸)=佉.get(位)else{*仱=侽;continue;};let 佼=match 儸{仵::佈(丁)=>{let d=l.map().丙(丁,丒);if d==I::MAX{None}else{Some(F::from(d)-1)}}仵::侻=>凈.iter().map(|c|l.map().丙(c,丒)).filter(|&d|d!=I::MAX).min().map(F::from),};*仱=match
佼{None=>侽,Some(佼)=>{let 丮=F::from(东[丒])-1;let 仧=乐.仧*(佼-丮).max(0);let 俅=if 丵.test(丒){乐.俍}else{0};(佼+仧-俅).max(0)}};}}let 儺=其(&专);let mut 俜:K<(C,C)> =K::new();let
mut 俾:K<(F,C)> =K::new();for(些,&丒)in 亠.iter().enumerate(){let 位=儺[些];if 专[些][位]>=侽{continue;}match 佉.get(位){Some(仵::佈(丁))=>俜.push((*丁,丒)),Some(仵::侻)=>俾.push((专[些][位],丒)),None=>{}}}let
mut 丫=l.map().valid.丕(l.丐(0)|l.丐(1));let mut 偸:K<C> =K::new();let mut 侘=G::T;let 亼=|丁:C|{let 丆=l.亥(丁).unwrap_or(1);let 佢=丫|l.丐(1-七);(G::丁(丁).不()&佢&l.乍(七,丆)).count()};俜.sort_by_key(|&(丁,丒)|{let
入=if 乐.俘{亼(丁)}else{0};(入,l.map().丙(丁,丒),丁)});for&(上,丒)in&俜{let Some(丆)=丑.亥(上)else{continue;};let 丯=丑.乍(七,丆);let d=丑.map().丙(上,丒);let 乘=(丫|丑.丐(1-七)).丕(侘);let
佗=d.saturating_add(乐.侃);let 乿=偡(&丑,乘,丒,佗.saturating_sub(1));let 伜=乿[乿.len()-1];let 丅=(G::丁(上).不()&丯).iter().filter(|&c|伜[c]>F::MIN).max_by_key(|&c|{let
克=d.saturating_sub(丑.map().丙(c,丒));let 佢=丫.test(c)||丑.丐(1-七).test(c);(佢&&乐.俺,F::from(乘.test(c))+伜[c],克,丨(c,丫),std::cmp::Reverse(c),)}).filter(|&c|{丫.test(c)||丑.丐(1-七).test(c)||丑.map().丙(c,丒)<d});if
let Some(丠)=丅{if 俸(&mut 丑,上,丠,&mut 万){丫.clear(丠);偸.push(上);if 乐.reserve{侘|=傄(&丑,&乿,乘,丠,乿.len()-1);}}}}let 並=丽(l,l.丐(七));let mut 乁=G::T;for c in 丫.iter(){if
並[c]<=东[c]{乁.set(c);}}for&上 in&丈{if 偸.contains(&上)||!丑.予().test(上){continue;}let Some(丆)=丑.亥(上)else{continue;};let 丯=丑.乍(七,丆);let 佢=(G::丁(上).不()&丫&丯).iter().max_by_key(|&c|(丨(c,丫),东[c]==I::MAX,std::cmp::Reverse(c)));if
let Some(丠)=佢{if 俸(&mut 丑,上,丠,&mut 万){丫.clear(丠);}continue;}let 丞=[乁&丫,丫].into_iter().find_map(|且|{且.iter().min_by_key(|&c|(丑.map().丙(上,c),c))});if let
Some(丞)=丞{let d=丑.map().丙(上,丞);let 丅=(G::丁(上).不()&丯).iter().filter(|&c|丑.map().丙(c,丞)<d).min_by_key(|&c|c);if let Some(丠)=丅{俸(&mut 丑,上,丠,&mut 万);}}}俾.sort();let
mut 俥=0usize;for&(_,丒)in&俾{if 丑.下(七)<侼{break;}let 且=于(&丑);let Some(丸)=且.iter().map(|c|丑.map().丙(c,丒)).min()else{break;};let 乘=(丫|丑.丐(1-七)).丕(侘);let 乿=偡(&丑,乘,丒,丸.saturating_add(乐.侃));let
伜=乿[乿.len()-1];let 丁=且.iter().filter(|&c|丑.map().丙(c,丒)==丸).max_by_key(|&c|(伜[c],丨(c,丫),std::cmp::Reverse(c)));let Some(丁)=丁 else{break;};let(x,y)=倂(丁);if
俫(&mut 丑,L::么{丆:1,x,y},&mut 万){丫.clear(丁);俥+=1;if 乐.reserve{侘|=傄(&丑,&乿,乘,丁,乿.len()-1);}}}if 乐.fill&&乐.乽==仢::井{while 俥<什&&丑.下(七)>=侼{let 丁=(于(&丑)&丫).iter().max_by_key(|&c|{(丨(c,丫),std::cmp::Reverse(东[c]),std::cmp::Reverse(c),)});let
Some(丁)=丁 else{break;};let(x,y)=倂(丁);if!俫(&mut 丑,L::么{丆:1,x,y},&mut 万){break;}丫.clear(丁);俥+=1;}}万}const 僛:F=15;const 僴:F=6;const 倵:F=10;const 儋:I=3;#[derive(Clone,Copy)]struct
个{open:F,侀:F,偓:I,俟:F,例:F,側:F,侙:I,偒:F,偑:F,佹:F,伦:F,伷:F,乹:F,伪:F,仴:F,伡:F,}impl 个{const 仸:个=个{open:3,侀:2,偓:12,俟:4,例:僛,側:僴,侙:儋,偒:2,偑:2,佹:0,伦:0,伷:0,乹:0,伪:0,仴:0,伡:0,};const
fn 凗(self,伦:F,伷:F,乹:F)->个{个{伦,伷,乹,..self}}const fn 凖(self,伪:F,仴:F)->个{个{伪,仴,..self}}}fn 佨(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 丽(l:&J,上:G)->[I;Q]{let mut
乌=[I::MAX;Q];let 串=l.map().valid;let mut 乒=上&串;let mut 乊=乒;let mut d=0u8;while!乒.is_empty(){for 丁 in 乒.iter(){乌[丁]=d;}let 丅=(乒.不()&串).丕(乊);乊|=丅;乒=丅;d=d.saturating_add(1);}乌}fn
公(l:&J)->I{let 乌=丽(l,l.丐(0));l.丐(1).iter().map(|丁|乌[丁]).min().unwrap_or(I::MAX)}struct 令<'a>{买:&'a 个,七:C,theirs:[I;Q],伸:[I;Q],free:G,乁:G,ours:G,久:G,丈:G,}impl
令<'_>{fn new<'a>(l:&J,买:&'a 个)->令<'a>{let 七=l.両();let 乃=丽(l,l.丐(七));let 东=丽(l,l.丐(1-七));let 伸=丽(l,G::丁(U[1-七]));let 丫=l.map().valid.丕(l.丐(0)|l.丐(1));let
mut 乁=G::T;for 丁 in 丫.iter(){if 乃[丁]<=东[丁]{乁.set(丁);}}令{买,七,theirs:东,伸,free:丫,乁,ours:l.丐(七),久:l.map().久,丈:l.丈(七),}}fn value(&self,丁:C)->F{let 一=self;let
p=一.买;let 丨=F::from((G::丁(丁).不()&一.free).count());let 亩=p.偓;let 侀=F::from(亩)-F::from(一.theirs[丁].min(亩));let 仦=if p.俟>0{F::from(一.伸[丁].min(30))/p.俟}else{0};let
丛=F::from((G::丁(丁).不()&一.ours).count());let line=if 丛<=1{p.伷}else{0};let 乹=if 一.久.test(丁){p.乹}else{0};let 依=if 丨==0{p.伪}else{0};let 仴=p.仴*(22-F::from(一.伸[丁].min(22)));let
伡=p.伡*F::from((G::丁(丁).不()&一.丈).count());p.open*丨+p.侀*侀-仦+p.伦*丛-line+乹-依+仴-伡}fn 与(&self,且:G)->P<C>{且.iter().max_by_key(|&丁|(self.value(丁),std::cmp::Reverse(丁)))}fn
俏(&mut self,丁:C){let 一=self;一.free.clear(丁);一.乁.clear(丁);一.ours.set(丁);一.丈.set(丁);}}fn 佞(l:&mut J,世:L,万:&mut Vec<L>)->O{let 仅=l.乑(世);if 仅{万.push(世);}仅}fn
傝(l:&mut J,上:C,丠:C,万:&mut Vec<L>)->O{let Some((丌,_))=l.仏(上)else{return false;};let(x,y)=佨(丠);佞(l,L::亏{丌,x,y},万)}fn 凌(h:F,k:F)->F{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-倵}fn
冨(l:&J,买:&个)->K<L>{侠(l,买,乬::井)}#[derive(Clone,Copy,PartialEq)]enum 乬{井,仑{乄:I,丈:I},}fn 侠(l:&J,买:&个,乽:乬)->K<L>{let mut 丑=l.clone();let mut 丗=令::new(l,买);let
mut 万=K::new();仙(&mut 丑,&mut 丗,&mut 万);match 乽{乬::井=>冠(&mut 丑,&mut 丗,&mut 万),乬::仑{乄,丈}=>{兣(&mut 丑,&mut 丗,乄,丈,&mut 万)}}万}fn 仙(l:&mut J,丗:&mut 令<'_>,万:&mut
Vec<L>){let 七=丗.七;let mut 他:K<C> =K::new();loop{let 丯=l.乍(七,1);let mut 伍:P<(M,C)> =None;for 上 in l.予().iter(){if 他.contains(&上){continue;}let 亼=(G::丁(上).不()&丗.free&丯).count();if
亼==0{他.push(上);}else if 伍.is_none_or(|(n,_)|亼<n){伍=Some((亼,上));}}let Some((_,上))=伍 else{break;};丗.丈.clear(上);match 丗.与(G::丁(上).不()&丗.free&丯){Some(丠)if
傝(l,上,丠,万)=>丗.俏(丠),_=>{丗.丈.set(上);他.push(上);}}}for 上 in 他{if!l.予().test(上){continue;}let 丒=[丗.乁,丗.free].into_iter().find_map(|且|{且.iter().min_by_key(|&丁|(l.map().丙(上,丁),丁))});if
let Some(丒)=丒{傝(l,上,丒,万);}}}fn 冠(l:&mut J,丗:&mut 令<'_>,万:&mut Vec<L>){let 七=丗.七;let p=丗.买;let h=(p.例-F::from(l.乧())).max(p.側);let 凄=(F::from(公(l))-p.偒).max(0)/p.偑.max(1)+p.佹;loop{let
下=l.下(七);let 丈=l.倀(七)as F;let 休=F::from(丗.乁.count());let 丁=丗.与(l.们(七)&丗.free&l.乍(七,1));let 傯=凌(h,(休/(丈+1)).min(凄));let 偊=丁.is_some()&&下>=倵&&傯>0;let 偵=4*h-亳;let
乹=偶(l,丗);let 兆=乹.is_some()&&下>=亳&&偵>0;if 兆&&(!偊||偵>=傯){let(x,y)=佨(乹.unwrap_or_default());if 佞(l,L::仐{x,y},万){continue;}break;}let Some(丁)=丁.filter(|_|偊)else{break;};let(x,y)=佨(丁);if!佞(l,L::么{丆:1,x,y},万){break;}丗.俏(丁);}}fn
偶(l:&J,丗:&令<'_>)->P<C>{let 七=丗.七;(l.map().久&l.丄(七)&l.仾()).iter().filter(|&乹|丗.theirs[乹]>丗.买.侙).min_by_key(|&乹|(l.map().丙(U[七],乹),乹))}fn 兣(l:&mut J,丗:&mut
令<'_>,乄:I,丈:I,万:&mut Vec<L>,){let 七=丗.七;for _ in 0..乄{let Some(乹)=偶(l,丗)else{break;};let(x,y)=佨(乹);if!佞(l,L::仐{x,y},万){break;}}for _ in 0..丈{let Some(丁)=丗.与(l.们(七)&丗.free&l.乍(七,1))else{break;};let(x,y)=佨(丁);if!佞(l,L::么{丆:1,x,y},万){break;}丗.俏(丁);}}fn
乢(l:&J)->O{if l.两().is_some(){return false;}let 七=l.両();let 下=l.下(七);let 丰=伖::new(l,七,true);l.丐(1-七).iter().any(|丁|丰.专[丁]<=下)}#[derive(Clone,Copy)]struct
乇{乥:I,乽:乬,}const 倃:I=I::MAX;const 僁:[乬;8]=[乬::井,乬::仑{乄:0,丈:0},乬::仑{乄:0,丈:1},乬::仑{乄:0,丈:2},乬::仑{乄:0,丈:倃,},乬::仑{乄:1,丈:0},乬::仑{乄:1,丈:1},乬::仑{乄:1,丈:倃,},];struct
侫<'a>{为:&'a[个],仪:个,rest:乇,仕:P<乫>,乐:Settings2,}impl 侫<'_>{fn 买(&self,丟:乇)->&个{&self.为[C::from(丟.乥)%self.为.len()]}fn 三(&self,l:&J,丟:乇)->K<L>{侠(l,self.买(丟),丟.乽)}}fn
儶(l:&J,三:&[L],仪:&个)->(J,O){let mut 丅=l.clone();丅.侔(三);if 丅.两().is_some()||乢(&丅){return(丅,true);}let 乣=冨(&丅,仪);丅.侔(&乣);let 仛=丅.两().is_some()||乢(&丅)||丅.乧()>倌;(丅,仛)}fn
冟(l:&J,丘:&[乇],仼:&侫<'_>)->K<Z>{let 七=l.両();let mut 佖=vec![你(l,七)];let mut 二=l.clone();for 丗 in 0..倌 as C{let 丟=丘.get(丗).copied().unwrap_or(仼.rest);let 三=仼.三(&二,丟);let(丅,仛)=儶(&二,&三,&仼.仪);if
仛{break;}二=丅;佖.push(你(&二,七));}佖}fn 你(l:&J,七:C)->Z{let mut hash:Z=0xcbf29ce484222325;let mut 俦=|伻:Z|hash=(hash^伻).wrapping_mul(0x0100000001b3);for(冾,乖)in[l.丐(七),l.丈(七),l.乄()].into_iter().enumerate(){for
丁 in 乖.iter(){俦(((冾 as Z)<<8)|丁 as Z);}俦(0xff);}俦(l.下(七)as Z);hash}enum 亶{佅{丱:C,亄:C,举:仟,侗:M,},佫(Settings1),}struct 云{亾:亶,为:K<个>,仪:个,丘:K<乇>,侅:K<Z>,伎:C,丳:M,仛:O,}impl
云{fn new(亾:亶,为:K<个>,仪:个)->云{云{亾,为,仪,丘:K::new(),侅:K::new(),伎:0,丳:0,仛:false,}}fn 农(&mut self,l:&J)->O{let 一=self;let 冲=matches!(一.亾,亶::佅{..}|亶::佫(_));let
冞=!冲&&一.丳>0&&一.伎>=一.侅.len();if!一.仛&&(冞||乢(l)){一.仛=true;}!一.仛}fn end(&mut self){self.仛=true;}fn 丗(&mut self,l:&J,仕:P<乫>)->K<L>{let 一=self;let 仼=侫{为:&一.为,仪:一.仪,rest:乇{乥:0,乽:乬::井,},仕,乐:Settings2::DEFAULT,};if
let 亶::佫(乐)=一.亾{一.丳+=1;一.伎+=1;return 丗(l,&乐);}let 七=l.両();let 冒=一.侅.get(一.伎)==Some(&你(l,七));let 兢=matches!(一.亾,亶::佅{侗,..}if 侗>0&&l.乧()>=侗);if!冒||兢{let
亘=一.丳==0;一.丘=match 一.亾{亶::佅{丱,亄,举,..}=>{let 举=&举;let 乱=億;let mut 乂=丘(l,&一.为,乱,丱,亄,仕,举,);乂.resize(丱,乱);乂}亶::佫(_)=>K::new(),};一.侅=match 一.亾{亶::佅{..}=>决(l,&一.为,&一.丘),_=>冟(l,&一.丘,&仼),};一.伎=0;一.丳+=1;}let
丟=一.丘.get(一.伎).copied().unwrap_or(仼.rest);一.伎+=1;仼.三(l,丟)}}fn 决(l:&J,为:&[个],丘:&[乇])->K<Z>{let 七=l.両();let mut 佖=K::with_capacity(丘.len());let mut 二=l.clone();for&丟
in 丘{if 二.两().is_some(){break;}佖.push(你(&二,七));二=便(&二,&三(&二,为,丟));}佖}const 倌:M=20;const 儦:F=3;#[derive(Clone,Copy)]struct Settings2{丱:F,}impl Settings2{const
DEFAULT:Settings2=Settings2{丱:儦};}fn 乂(l:&J,上:G)->[I;Q]{let 串=l.map().valid;let mut 乌=[I::MAX;Q];let mut 乒=上&串;let mut 乊=乒;let mut d=0u8;while!乒.is_empty(){for
丁 in 乒.iter(){乌[丁]=d;}let 丅=(乒.不()&串).丕(乊);乊|=丅;乒=丅;d=d.saturating_add(1);}乌}fn 凐(l:&J,丂:C)->F{let 並=乂(l,l.丄(丂));let 东=乂(l,l.丄(1-丂));l.map().valid.iter().map(|丁|match
並[丁].cmp(&东[丁]){_ if 並[丁]==I::MAX=>0,std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}const 儍:[个;27]=为();const
億:乇=乇{乥:16,乽:乬::井,};const fn 为()->[个;27]{let 伦=[0,2,4];let 伷=[0,3,6];let 仴=[0,1,2];let mut 万=[个::仸;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let
伪=if g>0||t>0{4}else{0};万[i]=个::仸.凗(伦[g],伷[t],0).凖(伪,仴[w]);i+=1;}万}#[derive(Default)]struct 侸{且:F,丣:F,下:F,乮:F,丶:F,佥:F,丰:F,伓:F,}#[derive(Clone,Copy)]struct
仟{且:F,丣:F,下:F,丶:F,乮:F,佥:F,丰:F,伓:F,丵:F,伞:O,丹:亞,}#[derive(Clone,Copy,PartialEq)]enum 亞{倞,倎(侬),侮{亩:F},件(件),個,}fn 凅(l:&J,丂:C)->[I;Q]{let 並=丽(l,G::丁(U[丂]));let
东=丽(l,G::丁(U[1-丂]));let mut 仈=G::T;let mut 乁=G::T;for c in l.map().valid.iter(){if 並[c]==I::MAX||东[c]==I::MAX{continue;}if 並[c]==东[c]{仈.set(c);}if 並[c]<=东[c]{乁.set(c);}}let
d=丽(l,仈);let mut 万=[I::MAX;Q];for c in 乁.iter(){万[c]=d[c];}万}fn 儿(l:&J,丂:C,仈:&[I;Q])->F{let d=丽(l,l.丄(丂));(0..Q).filter(|&c|仈[c]!=I::MAX&&d[c]!=I::MAX).map(|c|match
d[c].cmp(&仈[c]){std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 件{僾,}impl
件{fn 伹(self,a:F,b:F,d:F)->F{let 亿=(a-b).abs()/2;match self{件::僾=>a.min(d/2),}}}fn 兦(l:&J,丂:C,俙:件)->[F;Q]{let 並=丽(l,G::丁(U[丂]));let 东=丽(l,G::丁(U[1-丂]));let
d=F::from(並[U[1-丂]]);let mut 万=[0;Q];for c in 0..Q{if 並[c]!=I::MAX&&东[c]!=I::MAX{万[c]=俙.伹(F::from(並[c]),F::from(东[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侬{儙(F),}impl 侬{fn 伹(self,亿:F)->F{match self{侬::儙(交)=>(交-亿).max(0).pow(2),}}}type 佲=[F;4];fn 冭(l:&J,丂:C)->[F;Q]{struct 伾{丄:G,互:[佪;Q],乳:[佪;Q],size:[F;Q],丶:[F;Q],仳:佪,}fn
伒(d:&mut 伾,v:C){d.仳+=1;d.互[v]=d.仳;d.乳[v]=d.仳;d.size[v]=1;for w in(G::丁(v).不()&d.丄).iter(){if d.互[w]==0{伒(d,w);d.size[v]+=d.size[w];d.乳[v]=d.乳[v].min(d.乳[w]);if
d.乳[w]>=d.互[v]{d.丶[v]+=d.size[w];}}else{d.乳[v]=d.乳[v].min(d.互[w]);}}}let mut d=伾{丄:l.丄(丂),互:[0;Q],乳:[0;Q],size:[0;Q],丶:[0;Q],仳:0,};let 乴=U[丂];if d.丄.test(乴){伒(&mut
d,乴);}d.丶[乴]=0;d.丶}fn 冯(l:&J,丂:C)->侸{let 丄=l.丄(丂);let 丶=冭(l,丂);let 伸=丽(l,G::丁(U[1-丂]));let mut 万=侸{且:F::from(丄.count()),丣:l.丣(丂),下:l.下(丂),丰:F::MAX,伓:凐(l,丂)/2,..侸::default()};for
丁 in 丄.iter(){if 丶[丁]>0{万.乮+=1;万.丶=万.丶.max(丶[丁]);}if 丁!=U[丂]&&(G::丁(丁).不()&丄).count()<=1{万.佥+=1;}万.丰=万.丰.min(F::from(伸[丁]));}万}fn 减(l:&J,丂:C,举:&仟,余:G)->F{let
伅=F::from((l.丐(丂)&余).count());let s=冯(l,丂);let o=举;o.且*s.且+o.丣*s.丣+o.下*s.下-o.丶*s.丶-o.乮*s.乮-o.佥*s.佥-o.丰*s.丰.min(30)+o.伓*s.伓+o.丵*伅}fn 伉(l:&J)->G{仹::of(l).伉()}fn
冇(l:&J)->G{let 並=丽(l,G::丁(U[0]));let 东=丽(l,G::丁(U[1]));let mut 主=G::T;for c in l.map().valid.iter(){if 並[c]!=I::MAX&&东[c]!=I::MAX&&並[c].abs_diff(东[c])<=2{主.set(c);}}主}fn
伐(l:&J)->[F;Q]{let a=丽(l,G::丁(U[0]));let b=丽(l,G::丁(U[1]));let mut 万=[F::MAX;Q];for c in 0..Q{if a[c]!=I::MAX&&b[c]!=I::MAX{万[c]=F::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伛{丵:G,主:G,乥:[F;Q],伐:[F;Q],乒:G,front:[I;Q],}impl 伛{fn of(l:&J,举:&仟)->伛{let 偱=matches!(举.丹,亞::倞);let mut 乥=[0;Q];if let 亞::倎(兑)=举.丹{for(w,亿)in 乥.iter_mut().zip(伐(l)){*w=if
亿==F::MAX{0}else{兑.伹(亿)};}}if let 亞::件(俙)=举.丹{乥=兦(l,l.両(),俙);}let(冦,乒)=match 举.丹{亞::侮{..}=>{let r=伐(l);let mut f=G::T;for(c,&亿)in r.iter().enumerate(){if
亿==0{f.set(c);}}(r,f)}_=>([F::MAX;Q],G::T),};伛{乥,伐:冦,乒,front:if 举.丹==亞::個{凅(l,l.両())}else{[I::MAX;Q]},丵:if 举.丵!=0||偱{仹::of(l).伉()}else{G::T},主:if 偱{冇(l)}else{G::T},}}}fn
伫(l:&J,丂:C,举:&仟,之:伛)->佲{let 伶=减(l,丂,举,之.丵);match 举.丹{亞::倎(_)|亞::件(_)=>{let 丄=l.丄(丂);let 凓:F=丄.iter().map(|c|之.乥[c]).sum();[F::from(丄.count()),凓,伶,0]}亞::侮{亩}=>{let
丄=l.丄(丂);let d=丽(l,丄);let 伀:F=之.乒.iter().map(|c|F::from(d[c]).min(亩)).sum();[F::from(丄.count()),-伀,伶,0]}亞::個=>[F::from(l.丄(丂).count()),儿(l,丂,&之.front),伶,0,],亞::倞=>{let
丐=l.丐(丂);let 丵=F::from((丐&之.丵).count());let 主=F::from((丐&之.主).count());match 举.丹{_=>[F::from(l.丄(丂).count()),丵,主,伶],}}}}fn 便(l:&J,三:&[L])->J{let mut 丅=l.clone();丅.侔(三);if
丅.两().is_none(){丅.侔(&[]);}丅}const 倄:I=I::MAX;fn 三(l:&J,为:&[个],丟:乇)->K<L>{if 丟.乥==倄{let 乐=Settings1{买:为.first().copied().unwrap_or(个::仸),乽:if 丟.乽==乬::井{仢::井}else{仢::倅},..Settings1::DEFAULT};return
丗(l,&乐);}侠(l,&为[C::from(丟.乥)%为.len()],丟.乽,)}fn 傇(l:&J,为:&[个],丘:&[乇],乱:乇,丱:C,)->J{let mut 二=l.clone();for 丗 in 0..丱{if 二.两().is_some(){break;}let 丟=丘.get(丗).copied().unwrap_or(乱);二=便(&二,&三(&二,为,丟));}二}fn
冸(l:&J,为:&[个],伞:O)->K<(乇,K<L>)>{let mut 万:K<(乇,K<L>)> =K::new();if 伞{for 乽 in[乬::井,乬::仑{乄:0,丈:I::MAX,},]{let 丟=乇{乥:倄,乽,};let c=三(l,为,丟);if!万.iter().any(|(_,乔)|*乔==c){万.push((丟,c));}}}for
乥 in 0..为.len().min(C::from(I::MAX)){for&乽 in&僁{let 丟=乇{乥:乥 as I,乽,};let c=三(l,为,丟);if!万.iter().any(|(_,乔)|*乔==c){万.push((丟,c));}}}万}fn 儽(l:&J,为:&[个],乱:乇,丱:C,亄:C,仕:P<乫>,举:&仟,)->K<乇>{let
七=l.両();let 佝=||仕.is_some_and(|t|乫::now()>=t);let 之=伛::of(l,举);let 仌=|丘:&[乇]|伫(&傇(l,为,丘,乱,丱),七,举,之);let mut 与:(佲,K<乇>)=(仌(&[]),K::new());let mut 乒:K<(J,K<乇>)>
=vec![(l.clone(),K::new())];for 享 in 0..丱{let mut 仔:K<(佲,J,K<乇>)> =K::new();let mut 乊:HashMap<Z,C> =HashMap::new();for(偹,丘)in&乒{if 佝(){break;}for(丟,c)in
冸(偹,为,举.伞){let 丅=便(偹,&c);let mut 俌=丘.clone();俌.push(丟);let v=伫(&丅,七,举,之);let 伫=你(&丅,七);match 乊.get(&伫){Some(&临)if 仔[临].0>=v=>{}Some(&临)=>仔[临]=(v,丅,俌),None=>{乊.insert(伫,仔.len());仔.push((v,丅,俌));}}}}if
仔.is_empty(){break;}仔.sort_by(|a,b|b.0 .cmp(&a.0));仔.truncate(亄);let 亇=享+1==丱||佝();for(i,(_,_,丘))in 仔.iter().take(if 亇{亄}else{1}).enumerate(){if i>0&&佝(){break;}let
v=仌(丘);if v>与.0{与=(v,丘.clone());}}if 亇{break;}乒=仔.into_iter().map(|(_,s,p)|(s,p)).collect();}与.1}fn 丘(l:&J,为:&[个],乱:乇,丱:C,円:C,仕:P<乫>,举:&仟,)->K<乇>{let 七=l.両();let
之=伛::of(l,举);let 仌=|丘:&[乇]|伫(&傇(l,为,丘,乱,丱),七,举,之);let mut 与:(佲,K<乇>)=(仌(&[]),K::new());let mut 亄=2;loop{let 也=儽(l,为,乱,丱,亄,仕,举);let v=仌(&也);if v>与.0{与=(v,也);}let
佝=仕.is_some_and(|t|乫::now()>=t);if 佝||(仕.is_none()&&亄>=円){break;}亄*=2;}与.1}const 僚:C=4+12;fn 丱(俠:impl BufRead,mut 侑:impl Write,mut 俁:impl FnMut(&str,&str,M,乫)->乙,)->Result<(),乙>{let
mut 乓=借{傌:俠};let Some(亘)=乓.line()?else{return Ok(());};let mut 伩=format!("{}\n",亘);乓.take(业(&亘,"mine spot count")?,&mut 伩)?;let mut 丗=0;loop{let Some(亘)=乓.line()?else{return
Ok(());};let 乆=乫::now();丗+=1;let mut 亱=format!("{}\n",亘);乓.take(僚-1,&mut 亱)?;for 乶 in["building count","unit count"]{let line=乓.傎()?;let n=业(&line,乶)?;亱.push_str(&line);亱.push('\n');乓.take(n,&mut
亱)?;}let 俁=俁(&伩,&亱,丗,乆);writeln!(侑,"{}",俁).and_then(|()|侑.flush()).map_err(|仿|format!("turn {}: cannot write the answer: {}",丗,仿))?;}}struct 借<R>{傌:R,}impl<R:BufRead>借<R>{fn
line(&mut self)->Result<P<乙>,乙>{let mut line=乙::new();match self.傌.read_line(&mut line){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(line.trim_end_matches(['\r','\n']).to_string())),Err(仿)=>Err(format!("cannot read input: {}",仿)),}}fn
傎(&mut self)->Result<乙,乙>{self.line()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:C,亱:&mut String)->Result<(),乙>{for
_ in 0..n{亱.push_str(&self.傎()?);亱.push('\n');}Ok(())}}fn 业(line:&str,乶:&str)->Result<C,乙>{match line.trim().parse::<C>(){Ok(n)if n<=僩=>Ok(n),_=>Err(format!("bad {} {line:?}",乶)),}}const
僩:C=144;const 儡:F=3;const 僡:F=2;const 僮:C=16;fn 冚(l:&J,万:&mut Vec<L>){let 丂=l.両();let mut 亾=倧{s:l.clone(),丂,丮:1-丂,丒:U[1-丂],侊:U[丂],丗:l.乧(),万,};亾.run();}struct
倧<'a>{s:J,丂:C,丮:C,丒:C,侊:C,丗:M,万:&'a mut Vec<L>,}fn 侤(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俧(丌:M,丁:C)->L{let(x,y)=侤(丁);L::亏{丌,x,y}}fn 傫(丆:I,丁:C)->L{let(x,y)=侤(丁);L::么{丆,x,y}}impl
倧<'_>{fn run(&mut self){let 一=self;if 一.佘(){return;}一.仙();if 一.佘(){return;}一.亟();一.什();}fn 乌(&self,上:C,丠:C)->F{F::from(self.s.map().丙(上,丠))}fn 乑(&mut self,世:L)->O{let
乾=self.s.乑(世);if 乾{self.万.push(世);}乾}fn 伺(&self,丿:&J)->O{丿.两()==Some(亐::亷(self.丂))}fn 佘(&mut self)->O{let 一=self;if 一.s.两().is_some(){return false;}for
丁 in 一.s.予().iter(){if 一.乌(丁,一.丒)!=1{continue;}let Some((丌,_))=一.s.仏(丁)else{continue;};let 世=俧(丌,一.丒);let mut 丿=一.s.clone();if 丿.乑(世)&&一.伺(&丿){return 一.乑(世);}}let
Some(丢)=一.先()else{return false;};let mut 丿=一.s.clone();if!丢.iter().all(|&世|丿.乑(世))||!一.伺(&丿){return false;}for 世 in 丢{一.乑(世);}true}fn 先(&self)->P<K<L>>{let
一=self;const 倒:F=F::MAX;let 亯=一.s.义().人();let 丯:K<G> =(1..=亯).map(|丆|一.s.乍(一.丂,丆)).collect();let 体=|丁:C|{丯.iter().position(|乖|乖.test(丁)).map(|丏|(丏 as I+1,10*(丏
as F+1)))};let 丄=一.s.丄(一.丂);let mut 专=[倒;Q];let mut 乜=[C::MAX;Q];let mut 乾=[false;Q];for 丁 in 丄.iter(){专[丁]=0;}loop{let mut 丅:P<C> =None;for 丁 in 0..Q{if!乾[丁]&&专[丁]<倒&&丅.is_none_or(|n|专[丁]<专[n]){丅=Some(丁);}}let
Some(丁)=丅 else{break;};乾[丁]=true;if 丁==一.丒{break;}for&乷 in&一.s.map().不[0][丁]{if 乷==亵{break;}let 乷=C::from(乷);if 乾[乷]||丄.test(乷){continue;}let Some((_,仮))=体(乷)else{continue;};if
专[丁]+仮<专[乷]{专[乷]=专[丁]+仮;乜[乷]=丁;}}}if 专[一.丒]>一.s.下(一.丂){return None;}let mut 丢=K::new();let mut 丁=一.丒;while!丄.test(丁){let(丆,_)=体(丁)?;丢.push(傫(丆,丁));丁=乜[丁];}丢.reverse();Some(丢)}fn
乘(&self,乕:&J)->F{let(七,仲)=(self.丂,self.丮);let 乜=&self.s;let 业=|乖:G|F::from(乖.count());let 丛=业(乕.丐(七))-业(乜.丐(七));let 从=业(乜.丐(仲))-业(乕.丐(仲));let 俤=业(乜.丄(仲))-业(乕.丄(仲));let
侌=乜.伮(仲)-乕.伮(仲);let 乄=业(乜.乄()&乜.丐(仲))-业(乕.乄()&乕.丐(仲));12*丛+20*从+8*(俤-从).max(0)+5*侌+25*乄}fn 備(&self,丁:C)->F{let 一=self;let 乹=一.s.map().久.test(丁);if 乹&&一.s.义().佻()&&!一.s.丐(一.丂).test(丁){20}else{0}}fn
偛(&self,严:F)->O{let 一=self;一.s.丈(一.丮).iter().any(|丁|一.乌(丁,一.侊)<=严)}fn 仙(&mut self){let 一=self;let mut 丈:K<(F,C)> =一.s.予().iter().map(|丁|(一.乌(丁,一.丒),丁)).collect();丈.sort_unstable();for(亮,丁)in
丈{if 一.s.两().is_some(){return;}let Some((丌,丆))=一.s.仏(丁)else{continue;};let 丯=一.s.乍(一.丂,丆);let 乷=一.s.map().不[一.丂][丁];let mut 与:P<(F,C)> =None;for&丅 in 乷.iter().take_while(|&&丅|丅!=亵){let
丅=C::from(丅);if!丯.test(丅){continue;}let mut 丿=一.s.clone();if!丿.乑(俧(丌,丅)){continue;}let 丩=if 一.伺(&丿){100000}else{一.乘(&丿)+10*(亮-一.乌(丅,一.丒))+一.備(丅)};if 与.is_none_or(|(交,_)|丩>交){与=Some((丩,丅));}}if
let Some((丩,丅))=与{if 丩>0{一.乑(俧(丌,丅));}}}}fn 亟(&mut self){let 一=self;if 一.s.两().is_some(){return;}if 一.偛(儡){一.凇();}else{一.乄();}}fn 凇(&mut self){let 一=self;if!一.s.义().伝()||一.s.下(一.丂)<亳{return;}let
乷=一.s.map().不[一.丂][一.侊];let 且:K<C> =乷.iter().take_while(|&&丁|丁!=亵).map(|&丁|C::from(丁)).collect();let 乃=一.s.丐(一.丂);if 且.iter().any(|&丁|乃.test(丁)&&一.s.乤().test(丁)){return;}for
丁 in 且{let(x,y)=侤(丁);if 一.乑(L::亝{x,y}){return;}}}fn 乄(&mut self){let 一=self;if!一.s.义().佻(){return;}while 一.s.下(一.丂)>=亳{let 丫=一.s.map().久&一.s.丐(一.丂)&一.s.丄(一.丂)&一.s.仾();let
Some(丁)=丫.iter().min_by_key(|&丁|(一.乌(丁,一.侊),丁))else{return;};let(x,y)=侤(丁);if!一.乑(L::仐{x,y}){return;}}}fn 什(&mut self){let 一=self;let 傏=if 一.丗<=3{0}else{5};for
_ in 0..僮{if 一.s.两().is_some(){return;}let 下=一.s.下(一.丂);if 下<10{return;}let 具=一.偛(僡);let 丸=一.s.们(一.丂);let mut 与:P<(F,L)> =None;let mut 俵:P<(F,L)> =None;let
mut 偃=G::T;for 丆 in 1..=一.s.义().人(){let 丯=一.s.乍(一.丂,丆);let 亼=(丸&丯).丕(偃);偃=丯;let 仮=10*F::from(丆);if 仮>下{continue;}for 丁 in 亼.iter(){let 世=傫(丆,丁);let mut
丿=一.s.clone();if!丿.乑(世){continue;}let 乯=丿.下(一.丂);let 丣=丿.丣(一.丂);let 侌=一.s.伮(一.丮)-丿.伮(一.丮);let 儷=if 侌>0&&具{乯+丣>=0}else{丣>=0&&(乯>=傏||侌>0)};if!儷{continue;}let
乘=一.乘(&丿);let 丩=乘+一.備(丁)-6*一.乌(丁,一.丒)-10*(F::from(丆)-1);if 乘>0{if 与.is_none_or(|(交,_)|丩>交){与=Some((丩,世));}}else if 丣>=3&&乯>=傏+10&&丆==1{if 俵.is_none_or(|(交,_)|丩>交){俵=Some((丩,世));}}}}let
Some((_,世))=与.or(俵)else{return;};if!一.乑(世){return;}}}}fn 兯(l:&J,万:&mut Vec<L>){万.clear();冚(l,万);}const 仄:F=F::MAX;const 僭:C=8;struct 伖{专:[F;Q],乜:[I;Q],}fn
传(l:&J,丂:C,仙:O,丒:C)->F{俑(l,丂,伊(l,丂,仙),丒)}fn 俑(l:&J,丂:C,伊:G,丒:C)->F{let mut 专=仄;偟(l,丂,伊,|丟,new|{if new.test(丒){专=10*丟 as F;}专!=仄});专}fn 冢(l:&J,丂:C,伊:G,九:F)->G{let
mut 乢=G::T;偟(l,丂,伊,|丟,new|{if 10*丟 as F>九{return true;}乢|=new;false});乢.丕(l.丄(丂))}fn 伊(l:&J,丂:C,仙:O)->G{if 仙&&丂==l.両(){l.予()}else{G::T}}fn 偟(l:&J,丂:C,伊:G,mut
伒:impl FnMut(C,G)->O,){let 亯=l.义().人();let mut 体=[G::T;3];let mut 乊=G::T;for 丆 in 1..=亯{let 乖=l.乍(丂,丆);体[C::from(丆)-1]=乖.丕(乊);乊|=乖;}let mut 丨=[l.丄(丂),G::T,G::T,G::T];for
丁 in(伊&l.丈(丂)).iter(){if let Some(丆)=l.亥(丁).filter(|&丆|丆<=亯){丨[0]|=G::丁(丁).不()&l.乍(丂,丆);}}let mut 乾=G::T;for 丟 in 0..{let new=丨[丟%4].丕(乾);丨[丟%4]=G::T;if
伒(丟,new){return;}乾|=new;let 丅=new.不().丕(乾);for(伜,且)in 体.iter().enumerate(){丨[(丟+伜+1)%4]|=丅&*且;}if 丨.iter().all(|乖|乖.丕(乾).is_empty()){break;}}}impl 伖{fn
new(l:&J,丂:C,仙:O)->伖{let 亯=C::from(l.义().人());let mut 丯=[G::T;3];for(丏,乖)in 丯.iter_mut().enumerate().take(亯){*乖=l.乍(丂,丏 as I+1);}let 丄=l.丄(丂);let 不=&l.map().不[0];let
mut 专=[仄;Q];let mut 乜=[亵;Q];let mut 丨=[0u8;Q];let mut 业=0;let mut 傔=G::T;for 丁 in 丄.iter(){专[丁]=0;丨[业]=丁 as I;业+=1;}if 仙&&丂==l.両(){for 上 in l.予().iter(){let
Some(丆)=l.亥(上)else{continue;};let 乂=G::丁(上).不()&丯[C::from(丆)-1];for 丁 in 乂.iter(){if 专[丁]!=0{专[丁]=0;丨[业]=丁 as I;业+=1;}}}}while 业>0{let mut 与=0;for 丏 in
1..业{let(a,b)=(C::from(丨[丏]),C::from(丨[与]));if(专[a],a)<(专[b],b){与=丏;}}let 丁=C::from(丨[与]);业-=1;丨[与]=丨[业];傔.set(丁);for&丅 in&不[丁]{if 丅==亵{break;}let 丅=C::from(丅);if
傔.test(丅)||丄.test(丅){continue;}let Some(丆)=丯[..亯].iter().position(|乖|乖.test(丅))else{continue;};let 傪=专[丁]+10*(丆 as F+1);if 傪<专[丅]{if 专[丅]==仄{丨[业]=丅 as
I;业+=1;}专[丅]=傪;乜[丅]=丁 as I;}}}伖{专,乜}}fn path(&self,丒:C)->K<C>{let mut path=K::new();if 丒>=Q||self.专[丒]==仄{return path;}let mut 丁=丒;while self.乜[丁]!=亵{path.push(丁);丁=C::from(self.乜[丁]);}path.reverse();path}}struct
佮{三:K<L>,专:F,}fn 内(l:&J,丂:C,丁:C)->P<I>{(1..=l.义().人()).find(|&丆|l.乍(丂,丆).test(丁))}fn 冥(丑:&mut J,七:C,丞:C,九:F,三:&mut Vec<L>,亰:&mut i64,)->O{loop{if 丑.两()==Some(亐::亷(七)){return
true;}if 丑.丐(七).test(丞)&&丑.丄(七).test(丞){return true;}let 丰=伖::new(丑,七,false);let 专=丰.专[丞];if 专==仄||*亰+专>九{return false;}let Some(&丁)=丰.path(丞).first()else{return
false;};let Some(丆)=内(丑,七,丁)else{return false;};let 世=L::么{丆,x:(丁%Y)as I,y:(丁/Y)as I,};if!丑.乑(世){return false;}*亰+=10*F::from(丆);三.push(世);}}fn 偀(l:&J,七:C,亠:&[C],九:F)->P<佮>{let
mut 丑=l.clone();let mut 三=K::new();let mut 亰=0;for&丞 in 亠{if!冥(&mut 丑,七,丞,九,&mut 三,&mut 亰){return None;}}(亰<=九).then_some(佮{三,专:亰,})}fn 凉(l:&J,七:C,丒:C)->F{let
串=l.map().valid;let 丐=l.丐(七)&串;let 偎=|mut 丼:G|loop{let 丅=丼|(丼.不()&丐);if 丅==丼{return 丼;}丼=丅;};let mut 丼=偎(l.丄(七));let mut 乂=0;while!丼.test(丒){let new=丼.不().丕(丼)&串;if
new.is_empty(){return F::MAX/20;}丼=偎(丼|new);乂+=1;}乂}fn 俊(l:&J,丒:C,九:F)->P<佮>{if 九<0||l.两().is_some()||丒>=Q||l.map().乻.test(丒){return None;}let 七=l.両();if
l.丐(七).test(丒)&&l.丄(七).test(丒){return Some(佮{三:K::new(),专:0,});}if 10*凉(l,七,丒)>九{return None;}let mut 与=偀(l,七,&[丒],九);let 亘=伖::new(l,七,false);let mut 乤:K<C>
=(l.乤()&l.丐(1-七)).iter().filter(|&亃|亃!=丒&&亘.专[亃]!=仄).collect();乤.sort_by_key(|&亃|(l.map().丙(亃,丒),亃));乤.truncate(僭);for 亃 in 乤{if let Some(丢)=偀(l,七,&[亃,丒],九){if
与.as_ref().is_none_or(|交|丢.专<交.专){与=Some(丢);}}}与}const 僫:C=20000;struct 佰{三:K<L>,专:F,且:F,丈:F,亟:F,丣:F,丧:F,}struct 侲{且:F,丈:F,亟:F,}fn 偨(l:&J,丂:C)->侲{let 丄=l.丄(丂);let
丈=l.丈(丂)&丄;let 丩=丈.iter().filter_map(|丁|l.亥(丁)).map(|丆|10*F::from(丆)).sum();侲{且:F::from(丄.count()),丈:丩,亟:F::from(((l.乄()|l.乤())&丄).count()),}}struct 倫{七:C,似:G,乜:侲,丣:F,伭:C,九:F,伱:C,path:K<L>,也:K<佰>,index:HashMap<佁,C,BuildHasherDefault<DefaultHasher>>,}type
佁=[Z;3];fn 凕(mut 乨:佁,丁:C)->佁{乨[丁/64]|=1<<(丁%64);乨}impl 倫{fn 偖(&mut self,丑:&J,亇:P<C>,从:佁,专:F,)->O{let 一=self;let 七=一.七;let 亼=match 亇{None=>丑.们(七),Some(丁)=>G::丁(丁).不(),}&一.似;let
亼=亼.丕(丑.丐(七));let mut 丯=[G::T;3];for 丆 in 1..=丑.义().人(){丯[C::from(丆)-1]=丑.乍(七,丆);}for 丁 in 亼.iter(){let 亯=C::from(丑.义().人());let Some(丏)=丯[..亯].iter().position(|乖|乖.test(丁))else{continue;};let
丆=丏 as I+1;let 仮=10*F::from(丆);if 专+仮>一.九{continue;}if 一.伱>=僫{return false;}一.伱+=1;let mut 丅=丑.clone();let 世=L::么{丆,x:(丁%Y)as I,y:(丁/Y)as I,};if!丅.乑(世){continue;}一.path.push(世);let
伵=凕(从,丁);一.冣(&丅,伵,专+仮);let 兓=一.path.len()<一.伭&&丅.两().is_none();let 六=!兓||一.偖(&丅,Some(丁),伵,专+仮);一.path.pop();if!六{return false;}}true}fn 冣(&mut self,乕:&J,伵:佁,专:F){let
一=self;let 作=1-一.七;let 争=偨(乕,作);let 且=一.乜.且-争.且;let 丈=一.乜.丈-争.丈;if 且<=0&&丈<=0{return;}let 亟=一.乜.亟-争.亟;let 丣=乕.丣(一.七)-一.丣;let 凘=乕.两()==Some(亐::亷(一.七));let
丧=if 凘{F::MAX/2}else{3*且+丈+10*亟+2*丣-专};if let Some(&临)=一.index.get(&伵){if 专>=一.也[临].专{return;}}let 丶=佰{三:一.path.clone(),专,且,丈,亟,丣,丧,};match 一.index.get(&伵){Some(&临)=>一.也[临]=丶,None=>{一.index.insert(伵,一.也.len());一.也.push(丶);}}}}fn
偔(l:&J,伭:C,九:F,严:C)->K<佰>{乀(l,伭,九,严).0}fn 乀(l:&J,伭:C,九:F,严:C)->(K<佰>,C){if l.两().is_some()||伭==0||严==0{return(K::new(),0);}let 七=l.両();let 作=1-七;let mut
俰=倫{七,似:l.丐(作)|l.丐(作).不(),乜:偨(l,作),丣:l.丣(七),伭,九,伱:0,path:K::new(),也:K::new(),index:HashMap::default(),};俰.偖(l,None,[0;3],0);let 伱=俰.伱;let mut 也=俰.也;也.sort_by(|a,b|b.丧.cmp(&a.丧).then(a.专.cmp(&b.专)));也.truncate(严);(也,伱)}const
会:F=1000000;const 僬:F=200;fn 俱(l:&J,丂:C)->[F;5]{let 丄=l.丄(丂);let 丈:F=(l.丈(丂)&丄).iter().filter_map(|丁|l.亥(丁)).map(|丆|10*F::from(丆)).sum();[l.下(丂),3*l.丣(丂),4*F::from(丄.count()),丈,10*F::from((l.乤()&丄).count()),]}fn
乁(l:&J,丂:C)->F{俱(l,丂).iter().sum()}fn 偳(l:&J,丂:C,亚:G)->F{八(l,丂,俑(l,丂,亚,U[1-丂]),)}fn 八(l:&J,丂:C,专:F)->F{if 专==仄{return F::MIN;}l.下(丂)+l.丣(丂)-专}fn 侕(今:F)->F{今.clamp(-僬,0)}fn
兡(l:&J,丂:C,亚:[G;2],)->(F,[F;2]){let 乔=1-丂;match l.两(){Some(亐::亷(凔))=>{return(if 凔==丂{会}else{-会},[0,0])}Some(亐::倐)=>return(0,[0,0]),None=>{}}let mut 丧=乁(l,丂)-乁(l,乔);if
丂==l.両(){let mut 丅=l.clone();丅.伤();if 丅.两().is_none()&&传(&丅,乔,true,U[丂])<=丅.下(乔){丧-=会/2;}}let 仨=[偳(l,丂,亚[0]),偳(l,乔,亚[1]),];(丧+侕(仨[0])-侕(仨[1]),仨)}
