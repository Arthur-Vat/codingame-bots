// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type C=usize;type I=u8;type 佫=u16;type M=u32;type Z=u64;type 似=u128;type 佪=i32;type F=i64;type 乾=f64;type O=bool;type 乜=String;type 乬=Instant;type K<T>=Vec<T>;type
P<T>=Option<T>;use std::cell::RefCell;use std::collections::{BTreeMap,BTreeSet,HashMap};use std::collections::hash_map::DefaultHasher;use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::{Arc,OnceLock};use std::time::{Duration,Instant};const
僩:O=true;fn 兼(l:&J,丁:C,佤:F,串:G,严:F)->O{let 七=l.両();let 丱=1-七;let 側=僩&&严<=l.下(丱)+2*l.丢(丱).max(0);let 伻=G::丁(丁)|G::丁(丁).丏();if!側&&(伻&串).is_empty(){return
false;}let(x,y)=乫(丁);let mut 乙=l.clone();if!乙.乕(L::亟{x,y}){return false;}if 佣(&乙,七)<佤{return true;}側&&位(&乙,丱,false,U[七])>严}const 儼:O=false;const 儈:I=2;const
倯:I=1;const 倖:I=2;const 佷:C=0;const 侺:C=2;const 儑:O=false;const 儓:O=false;const 儒:O=false;const 儐:O=false;const 僴:C=4;const 倒:C=5;#[derive(Clone)]enum
丰{令(L),亶(K<L>),}impl 丰{fn 三(&self)->&[L]{match self{丰::令(世)=>std::slice::from_ref(世),丰::亶(三)=>三,}}}fn 乫(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 偬(l:&J,万:&mut
Vec<丰>){万.clear();if l.两().is_some(){return;}let 七=l.両();let 亱=l.乄().亼();let mut 丳=[G::T;4];for 丅 in 1..=亱{丳[C::from(丅)]=l.么(七,丅);}for 上 in l.亊().iter(){let
Some((丌,丅))=l.仓(上)else{continue;};let 乇=G::丁(上).丏()&丳[C::from(丅)];for 丣 in 乇.iter(){let(x,y)=乫(丣);万.push(丰::令(L::云{丌,x,y}));}}let 下=l.下(七);let 丄=l.丄(七);let
丹=l.仮(七);let 亐=match 儈{0=>丹,1=>{let 佋=l.map().valid.丕(丄).丏()&丄;丹.丕(丄)|佋}_=>丹.丕(丄),};for 丅 in 1..=亱{let 不=10*F::from(丅);if 下<不{break;}let mut 且=亐&丳[C::from(丅)];for
冏 in 1..丅{且=且.丕(丳[C::from(冏)]);}for 丁 in 且.iter(){let(x,y)=乫(丁);万.push(丰::令(L::乍{丅,x,y}));}}if 下>=亵{let 丮=l.丒(七)&丹&l.伀();if l.乄().佽(){for 丁 in(丮&l.map().乊).iter(){let(x,y)=乫(丁);万.push(丰::令(L::仔{x,y}));}}if
l.乄().伝(){let 佋=l.map().valid.丕(l.丒(七)).丏();let 且=(丮&佋).丕(l.map().乊);let 串=串(l,1-七);let 佤=F::from((串&l.丄(七)).count());let 严=位(l,1-七,false,U[七]);let 个=if
儼{let(今,侌)=乗(l,七);今.丕(侌)}else{G::T};for 丁 in 且.iter().filter(|&丁|{let 伻=G::丁(丁)|G::丁(丁).丏();!(伻&个).is_empty()||兼(l,丁,佤,串,严)}){let(x,y)=乫(丁);万.push(丰::令(L::亟{x,y}));}}}let
养=match 倯{1=>亵,2=>10,_=>F::MAX,};if 下>=养{let 串=串(l,1-七);let 亾=l.map().valid.丕(l.丒(七)|l.丒(1-七));for 上 in(l.亊()&串).iter(){let Some((丌,丅))=l.仓(上)else{continue;};let
乇=G::丁(上).丏()&丳[C::from(丅)]&亾;let(伄,伅)=乫(上);let 仌=if 倯==1{if l.map().乊.test(上){continue;}L::亟{x:伄,y:伅}}else{L::乍{丅:1,x:伄,y:伅,}};for 丣 in 乇.iter(){let(x,y)=乫(丣);万.push(丰::亶(vec![L::云{丌,x,y},仌]));}}}if
倖!=0&&下>=亵&&l.乄().伝(){兰(l,&丳,万);}if 佷!=0&&下>=20{冷(l,丳[1],下,万);}if 儐{兠(l,丳[1],下,万);}for 丷 in 停(l,倒,下,僴){if 丷.三.len()>1{万.push(丰::亶(丷.三));}}if let Some(严)=俏(l,U[1-七],下){if
严.三.len()>1{万.push(丰::亶(严.三));}}}fn 兰(l:&J,丳:&[G;4],万:&mut Vec<丰>){let 七=l.両();let 丱=1-七;let 串=串(l,丱);let 並=l.丒(七);let 丛=l.丒(丱);let 佋=丛.丏();let 乊=l.map().乊;for
上 in(l.亊()&串&l.丄(七)).iter(){if 乊.test(上){continue;}let Some((丌,丅))=l.仓(上)else{continue;};let 兆=l.map().业(上,U[丱]);let 乇=G::丁(上).丏()&丳[C::from(丅)];let(伄,伅)=乫(上);for
丣 in 乇.iter(){let 俅=match 倖{1=>並.test(丣)&&l.map().业(丣,U[丱])>兆,2=>並.test(丣)&&佋.test(丣),_=>並.test(丣)||(丛.test(丣)&&丣!=U[丱]),};if!俅{continue;}let(x,y)=乫(丣);万.push(丰::亶(vec![L::云{丌,x,y},L::亟{x:伄,y:伅},]));}}}fn
冷(l:&J,俦:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 亾=丯.valid.丕(l.丒(七)|l.丒(1-七));let 个=亾&俦;let 亐:K<C> =(l.丄(七).丏()&个).iter().collect();if 亐.is_empty(){return;}let
俭=|与:C|{亐.iter().copied().min_by_key(|&丁|(丯.业(丁,与),丁))};let mut 俐:K<(C,C)> =K::new();if 儑{for 丟 in 冸(l,&亐){if let Some(之)=俭(丟){俐.push((之,丟));}}}else{let
与=U[1-七];let mut 俼=亐.clone();俼.sort_by_key(|&丁|(丯.业(丁,与),丁));俼.truncate(侺);俐.extend(俼.into_iter().map(|之|(之,与)));}let 从=C::try_from(下/10).unwrap_or(0).min(佷);for(之,与)in
俐{let mut 严=vec![之];let mut 仒=G::丁(之);while 严.len()<从{let 争=严[严.len()-1];if 争==与{break;}let 丆=(G::丁(争).丏()&个).丕(仒).iter().min_by_key(|&丁|(丯.业(丁,与),丁));let
Some(丆)=丆 else{break;};严.push(丆);仒.set(丆);let 三=严.iter().map(|&丁|{let(x,y)=乫(丁);L::乍{丅:1,x,y}}).collect();万.push(丰::亶(三));}if 儒{冋(l,&严,万);}}}fn 冋(l:&J,严:&[C],万:&mut
Vec<丰>){let 七=l.両();let 之=严[0];let 乺=l.亊()&l.丈(七)&G::丁(之).丏();for 上 in 乺.iter(){let Some((丌,丅))=l.仓(上)else{continue;};if!l.么(七,丅).test(之){continue;}let(x,y)=乫(之);let
mut 三=vec![L::云{丌,x,y}];for&丁 in&严[1..]{let(x,y)=乫(丁);三.push(L::乍{丅:1,x,y});万.push(丰::亶(三.clone()));}}}fn 冸(l:&J,亐:&[C])->K<C>{let 七=l.両();let 丯=l.map();let(丼,丶)=例(l);let
並:K<C> =l.丈(七).iter().collect();let 丛:K<C> =l.丈(1-七).iter().collect();let 侊=|丟:C|{亐.iter().map(|&丁|丯.业(丁,丟)).min().unwrap_or(I::MAX)};let 兕=|丟:C|{let 串=侊(丟);並.iter().any(|&仠|{let
d=丯.业(仠,丟);d<=串&&丛.iter().all(|&丱|d<丯.业(丱,丟))})};let 俨=|丟:C|{儓&&(l.丒(1-七).test(丟)||丛.iter().any(|&丱|丯.业(丱,丟)<侊(丟)))};let 个=|且:G|->K<C>{let mut 亢:K<C> =且.丕(l.丒(七)).iter().filter(|&丟|侊(丟)!=I::MAX&&!兕(丟)&&!俨(丟)).collect();亢.sort_by_key(|&丟|(侊(丟),丟));亢};let
mut 亢=个(丶);if 亢.is_empty(){亢=个(丼);}亢.truncate(侺);亢}fn 兘(l:&J)->K<C>{let 七=l.両();let 丯=l.map();let(丼,丶)=例(l);let 丄=l.丄(七);let 並=l.丒(七);let 串=串(l,1-七);let
丛:K<C> =l.丈(1-七).iter().collect();let 偩=|丁:C|{丄.iter().map(|a|丯.业(a,丁)).min().unwrap_or(I::MAX)};let mut 且:K<C> =(丼|丶).iter().filter(|&丁|{if 並.test(丁){丄.test(丁)&&串.test(丁)}else{!l.丒(1-七).test(丁)&&丛.iter().any(|&e|丯.业(e,丁)<偩(丁))}}).collect();且.sort_by_key(|&丁|(I::from(!丶.test(丁)),偩(丁),丁));且.truncate(
2*侺);且}fn 兠(l:&J,俦:G,下:F,万:&mut Vec<丰>){let 七=l.両();let 丯=l.map();let 亾=丯.valid.丕(l.丒(七)|l.丒(1-七));let 个=亾&俦;let 丄=l.丄(七);let 丮=丄&l.伀();let 冎=if 佷==0{3}else{佷};for
丁 in 兘(l){if!l.丒(七).test(丁){let 之=(丄.丏()&个).iter().min_by_key(|&c|(丯.业(c,丁),c));if let Some(之)=之{let mut 严=vec![之];let mut 仒=G::丁(之);while 严[严.len()-1]!=丁&&严.len()<冎{let
争=严[严.len()-1];let 丆=(G::丁(争).丏()&个).丕(仒).iter().min_by_key(|&c|(丯.业(c,丁),c));let Some(丆)=丆 else{break;};严.push(丆);仒.set(丆);}let 不=10*F::try_from(严.len()).unwrap_or(F::MAX);if
严.len()>=2&&严[严.len()-1]==丁&&不<=下{let 三=严.iter().map(|&c|{let(x,y)=乫(c);L::乍{丅:1,x,y}}).collect();万.push(丰::亶(三));}}}if 下>=亵&&l.乄().伝(){let 乊=(G::丁(丁)|G::丁(丁).丏())&丮;for
乶 in 乊.丕(丯.乊).iter(){let(x,y)=乫(乶);万.push(丰::令(L::亟{x,y}));}}}}const 倦:I=2;const 儭:F=5;fn 乺(l:&J,丂:C)->G{俬(l,丂,倦)}fn 俬(l:&J,丂:C,上:I)->G{let mut 乺=G::T;if
上>3{return 乺;}for 丅 in 上.max(1)..=3{乺|=l.伷(丅);}乺&l.丈(丂)&l.丄(丂)}fn 串(l:&J,乆:C)->G{let 丿=l.下(乆)+l.丢(乆);冰(l,乆,乺(l,乆),丿)}fn 仉(l:&J,丂:C)->G{串(l,1-丂)&l.丄(丂)}fn
佣(l:&J,丂:C)->F{F::from(仉(l,丂).count())}const 倥:F=4;fn 冔(且:F)->F{且/倥}fn 义(l:&J,丂:C,仉:G)->F{let 丄=l.丄(丂);let 义=(l.义()&丄).丕(仉);let 且=F::from(丄.count());let
俊=if l.乛()<=僕{且/僔+僓}else{冔(且)};俊*F::from(义.count())}const 僕:M=15;const 僓:F=6;const 僔:F=倥;const 儚:F=2;const 佸:I=1;const 倮:I=3;const 儛:I=6;fn 内(们:I,丹:I,伂:I,d:I)->I{match
们{0=>4,1 if d<=丹=>4,1=>0,_ if d<=丹=>4,_ if d>=伂=>0,_=>(4*M::from(伂-d)/M::from(伂-丹))as I,}}fn 僃(l:&J,丂:C)->F{let 丄=l.丄(丂);let 丱=if 佸==0{G::T}else{l.丄(1-丂)};let[a,b,c]=丄.佨();let[e,f,g]=丱.佨();let
mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^丂 as Z).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let
丐=(hash as C)&(倽-1);儽.with(|俌|{let mut 俌=俌.borrow_mut();let 仴=&mut 俌[丐];if 仴.0==丄&&仴.1==丱&&仴.2==丂 as I+1{return 仴.3;}let 丫=if 佸==0{凣(丄,U[丂])}else if 佸==1{let
丵=l.map().valid;let mut 丹=丱&丵;for _ in 0..倮{丹=(丹|丹.丏())&丵;}凢(丄,U[丂],丹)}else{let d=乀(l,丱);let mut 书=[0u8;Q];for(w,&乇)in 书.iter_mut().zip(d.iter()){*w=内(佸,倮,儛,乇);}僄(丄,U[丂],&书)};*仴=(丄,丱,丂
as I+1,丫);丫})}const 倽:C=1<<15;thread_local!{static 儽:std::cell::RefCell<K<(G,G,I,F)>> =std::cell::RefCell::new(vec![(G::T,G::T,0,0);倽]);}fn 冪(丄:G)->G{let
n=丄.依();let s=丄.侞();let e=丄.傢();let w=丄.傣();let 冘=e.依();let 写=w.依();let 冻=e.侞();let 凋=w.侞();let 冄=[n&冘&e,e&冻&s,s&凋&w,w&写&n];let 仢=|a:G,b:G|(a|b).丕(a&b);let
倿=|[a,b,c,d]:[G;4]|{let(傜,偌)=(仢(a,b),a&b);let(傝,偎)=(仢(c,d),c&d);let t=傜&傝;let 偍=仢(偌,偎);(仢(傜,傝),仢(偍,t),(偌&偎)|(t&偍))};let(兾,偰,兿)=倿([n,e,s,w]);let(入,偠,兦)=倿(冄);let
偆=入.丕(兾);let 僆=仢(偰,偠);let 党=仢(僆,偆);let 兇=偠.丕(偰)|偆.丕(僆);let 兛=仢(仢(兿,兦),兇);丄&(党|兛)}fn 凢(丄:G,乴:C,丹:G)->F{if!丄.test(乴){return 0;}let 乵=丄.count();let mut 乮=0i64;let
mut 从=0i64;for v in(冪(丄)&丹).iter(){if v==乴{continue;}let 乱=丄.丕(G::丁(v));let mut 了=G::丁(乴);loop{let 丆=(了|了.丏())&乱;if 丆==了{break;}了=丆;}let 丷=F::from(乵-1-了.count());if
丷>0{乮+=4;从=从.max(4*丷);}}(乮+从)/4}fn 凣(丄:G,乴:C)->F{僄(丄,乴,&[4;Q])}fn 僄(丄:G,乴:C,书:&[I;Q])->F{struct 伽<'a>{书:&'a[I;Q],丄:G,井:[I;Q],乳:[I;Q],size:[I;Q],件:I,乮:F,从:F,}fn
伒(d:&mut 伽<'_>,v:C)->I{d.件+=1;let 井=d.件;d.井[v]=井;let mut 乳=井;let mut 俷=1u8;let mut 丷=0u8;for w in(G::丁(v).丏()&d.丄).iter(){if d.井[w]==0{let 傱=伒(d,w);俷+=傱;乳=乳.min(d.乳[w]);if
d.乳[w]>=井{丷+=傱;}}else{乳=乳.min(d.井[w]);}}d.乳[v]=乳;d.size[v]=俷;if 丷>0&&d.井[v]>1{let w=F::from(d.书[v]);d.乮+=w;d.从=d.从.max(w*F::from(丷));}俷}if!丄.test(乴){return
0;}let mut d=伽{书,丄,井:[0;Q],乳:[0;Q],size:[0;Q],件:0,乮:0,从:0,};伒(&mut d,乴);(d.乮+d.从)/4}fn 冽(l:&J,丂:C)->F{儚*(僃(l,1-丂)-僃(l,丂))}fn 偝(l:&J,丂:C)->F{if l.下(丂)+l.丢(丂)>=0{return
0;}倄(l,l.丈(丂)&l.丄(丂))}const 僳:F=15;const 儶:[F;2]=[3,1];const 儴:[F;2]=[4,20];fn 凉(l:&J,丂:C)->[F;2]{let 丈=l.丈(丂)&l.丄(丂);[2,3].map(|丅|F::from((丈&l.伷(丅)).count()))}fn
傰(l:&J,丂:C)->F{let[傺,凔]=凉(l,丂);let 假=|丅:C|(3-儶[丅])*儴[丅];-僳*傺+假(0)*傺+假(1)*凔}const 僨:F=0;const 僫:F=2;const 僪:F=100;fn 傦(亰:F)->F{if 亰<0{return 0;}僨+僫*亰.min(僪)/2}const
侷:I=2;const 倢:F=2;const 倡:F=4;const 僬:I=3;fn 仛(l:&J,丂:C)->F{if 倢==0{return 0;}let 丵=l.map().valid;let mut 丈=G::T;for 丅 in 1..=僬.min(3){丈|=l.伷(丅);}let 丈=丈&l.丈(丂)&l.丄(丂);let
mut 仡=丵.丕(l.丒(丂));let mut 享=G::T;let mut 乇=0;for 业 in 1..=倡{仡=(仡|仡.丏())&丵;let 亯=(丈&仡).丕(享);乇+=(业-1)*F::from(亯.count());享|=亯;}乇+=倡*F::from(丈.丕(享).count());倢*乇}const
儣:F=2;const 儠:M=9;const 償:F=3;const 儡:O=false;const 儢:F=0;fn 侠(l:&J,丂:C)->F{凊(l,丂,(儣,儠,償,儡,儢),)}fn 凊(l:&J,丂:C,(丞,上,亪,仌,傎):(F,M,F,O,F),)->F{if 丞==0||l.乛()<上{return
0;}let 丵=l.map().valid;let mut 丈=l.丈(丂)&l.丄(丂)&l.伷(1);if 仌{let mut 丹=l.丈(1-丂);for _ in 0..2{丹=(丹|丹.丏())&丵;}丈=丈.丕(丹);}if 丈==G::T{return 0;}let 傴=l.么(丂,1).丕(l.丒(丂));let
况=l.丒(丂)|傴;let mut 仡=傴;let mut 享=G::T;let mut 乇=0;let mut 傏=0;for 业 in 1..亪{仡=(仡|仡.丏())&况;let 亯=(丈&仡).丕(享);乇+=(业-1)*F::from(亯.count());if 业==1&&傎!=0&&丂==l.両(){傏=F::from((亯&l.亊()).count());}享|=亯;}乇+=(亪-1)*F::from(丈.丕(享).count());丞*乇+傎*傏}const
值:F=8;fn 乗(l:&J,丂:C)->(G,G){let 丄=l.丄(丂);let 今=丄&l.丒(1-丂).丏();let 乥=l.乥()&丄;(今,今&(乥|乥.丏()))}fn 僀(l:&J,丂:C)->F{if 值==0{return 0;}值*F::from(乗(l,丂).1 .count())}const
侳:F=0;const 倞:I=1;const 借:F=4;const 侴:F=0;const 倝:F=0;const 僟:M=14;const 僞:F=2;const 倻:F=0;const 儻:M=14;fn 伓(l:&J,丂:C)->F{if 倻==0||l.乛()>儻{return 0;}let
並=乀(l,l.丄(丂));let 丛=乀(l,l.丄(1-丂));let mut 伋=0;for c in l.map().valid.iter(){match 並[c].cmp(&丛[c]){std::cmp::Ordering::Less=>伋+=1,std::cmp::Ordering::Greater=>伋-=1,std::cmp::Ordering::Equal=>{}}}倻*伋}struct
倠{valid:G,丼:G,丶:G,}thread_local!{static 僠:std::cell::RefCell<P<倠>> =const{std::cell::RefCell::new(None)};}fn 例(l:&J)->(G,G){僠.with(|丁|{let mut 乏=丁.borrow_mut();let
丵=l.map().valid;if 乏.as_ref().is_none_or(|z|z.valid!=丵){let 伐=伐(l);let mut 丼=G::T;for c in 丵.iter(){if 伐[c]<=僞{丼.set(c);}}*乏=Some(倠{valid:丵,丼,丶:伊(l),});}乏.as_ref().map_or((G::T,G::T),|z|(z.丼,z.丶))})}fn
侌(l:&J,丂:C)->G{let 丄=l.丄(丂);let 乥=l.乥()&丄;(乥|乥.丏())&丄}fn 丟(l:&J,丂:C)->F{if(侳==0&&借==0&&侴==0&&倝==0)||l.乛()>僟{return 0;}let(丼,丶)=例(l);let mut 乵=0;if 侳!=0{let
並=乀(l,l.丄(丂));let 丛=乀(l,l.丄(1-丂));let mut 伋=0;for c in 丼.iter(){let(a,b)=(並[c],丛[c]);if a!=I::MAX&&a.saturating_add(倞)<=b{伋+=1;}else if b!=I::MAX&&b.saturating_add(倞)<=a{伋-=1;}}乵+=侳*伋;}let
丝=|乖:G|F::from(乖.count());let(乁,丛)=(l.丄(丂),l.丄(1-丂));乵+=借*(丝(乁&丼)-丝(丛&丼));if 侴!=0{乵+=侴*(丝(侌(l,丂)&丼)-丝(侌(l,1-丂)&丼));}乵+=倝*(丝(乁&丶)-丝(丛&丶));乵}const 候:F=4;const
倘:F=0;const 僚:F=4;const 僛:M=12;fn 兴()->[G;2]{static 僙:std::sync::OnceLock<[G;2]> =std::sync::OnceLock::new();*僙.get_or_init(兵)}fn 兵()->[G;2]{let mut 万=[G::T;2];for
c in 0..Q{let(x,y)=((c%Y)as F,(c/Y)as F);if x-y>=候{万[0].set(c);}else if y-x>=候{万[1].set(c);}}万}fn 僂(l:&J,丂:C)->F{let[a,b]=兴();let 丄=l.丄(丂);F::from((丄&a).count().min((丄&b).count())).min(僚)}fn
关(l:&J,丂:C)->F{if 倘==0||l.乛()>僛{return 0;}倘*(僂(l,丂)-僂(l,1-丂))}const 倴:C=17;const 儾:[F;倴]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn
交(価:F,伸:F)->F{if 伸==100{価}else{価*伸/100}}fn 八(l:&J,丂:C)->F{公(l,丂,&儾)}#[inline(always)]fn 公(l:&J,丂:C,w:&[F;倴])->F{let 乺=[俬(l,丂,侷),俬(l,1-丂,侷),];let 偪=倦==侷;let
mut 俲=[G::T;2];let(丨,仍)=if 偪{偤(l,丂,||{let(並,冡)=偾(l,丂,乺[0]);let(丛,凒)=偾(l,1-丂,乺[1]);俲=[冡,凒];[並,丛]})}else{六(l,丂,乺)};let 傧=傦(仍[0])-傦(仍[1]);if l.两().is_some(){return
丨+傧;}let mut 丨=丨+交(傧,w[6]);if w[..6].iter().any(|&x|x!=100){let 並=俶(l,丂);let 丛=俶(l,1-丂);for i in 0..5{let 伌=並[i]-丛[i];丨+=交(伌,w[i])-伌;}let 傔=侘(仍[0])-侘(仍[1]);丨+=交(傔,w[5])-傔;}let(並,丛)=if
偪{(俲[1]&l.丄(丂),俲[0]&l.丄(1-丂),)}else{(仉(l,丂),仉(l,1-丂))};let 佤=F::from(丛.count())-F::from(並.count());丨-侠(l,丂)+侠(l,1-丂)+交(-2*偝(l,丂)+2*偝(l,1-丂),w[7])+交(冽(l,丂),w[8])+交(傰(l,丂)-傰(l,1-丂),w[9],)+交(-仛(l,丂)+仛(l,1-丂),w[10])+交(儭*佤/4,w[11])+交(义(l,丂,並)-义(l,1-丂,丛),w[12],)+交(僀(l,丂)-僀(l,1-丂),w[13])+交(丟(l,丂),w[14])+交(
伓(l,丂),w[15])+交(关(l,丂),w[16])}struct 佅{侥:但,丈:K<(M,C,[I;亨])>,}impl 佅{fn new(l:&J)->佅{let 侥=但::new(l);let 丈=l.亊().iter().filter_map(|丁|{let(丌,_)=l.仓(丁)?;let
乩=侥.key(l,丁)?;Some((丌,丁,估(&乩)))}).collect();佅{侥,丈}}fn 偹(&self,l:&J,亁:&丰)->P<(九,[I;亨])>{let 丰::令(L::云{丌,x,y})=亁 else{return None;};let&(_,上,p)=self.丈.iter().find(|u|u.0==*丌)?;let
丣=C::from(*y)*Y+C::from(*x);Some((self.侥.kind(l,上,丣),p))}fn 估(&self,l:&J,亁:&丰)->I{self.偹(l,亁).map_or(0,|(乹,p)|p[乹 as C])}fn filter(&self,l:&J,k:C,乞:&mut
Vec<丰>){乞.retain(|亁|match self.偹(l,亁){Some((乹,p))=>{let 为=再(&p);为.is_empty()||为.iter().take(k).any(|&亦|亦==乹)}None=>true,});}}const 佭:C=1;const 儍:C=0;const
倔:P<C> =None;const 僒:乾=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亗{伙,佰,倚,}#[derive(Clone,Copy)]struct 併{亥:M,亙:C,仲:C,伇:亗,free:O,}const 僿:乾=1000.0;const
僜:似=50;const 僱:乾=4000.0;const 僰:P<併> =Some(併{亥:100,亙:2,仲:2,伇:亗::伙,free:true,});const 僼:C=8*佭;const 儌:C=3*佭;const 僵:C=32*佭;const 儎:Z=300*佭 as Z;const 僑:乾=0.75;const
僥:P<M> =Some(7);const 僣:O=false;const 僢:F=10;const 僤:M=6;const 侾:P<C> =None;const 便:O=false;const 儲:M=7;#[derive(Clone,Copy)]struct 乧{乪:P<乬>,举:P<乬>,习:P<乬>,些:Z,}#[derive(Default)]struct
佺{三:K<L>,俕:C,仈:Z,东:C,丬:C,偒:C,亮:C,丨:P<F>,乒:O,催:O,仰:C,}const 儺:O=true;#[derive(Clone)]struct 五{三:K<L>,住:F,}struct 付{三:K<L>,end:J,first:P<Z>,丘:P<K<五>>,}type
伔=HashMap<Z,F,BuildHasherDefault<DefaultHasher>>;struct 优{七:C,二:O,limit:乧,仈:Z,伧:伔,仳:P<K<丰>>,侟:O,乢:P<仺>,伢:(C,C),}const 侻:F=0;const 倍:O=true;const 僋:O=false;const
倌:P<I> =None;fn 兌(l:&J,东:&[五],万:&mut Vec<丰>){if!倍&&倌.is_none(){return;}let 仲=东.iter().map(|乤|乤.三.as_slice());免(l,仲,(倍,僋,倌),万,);}fn 免<'a>(l:&J,仲:impl Iterator<Item=&'a[L]>,(乥,丏,丅):(O,O,P<I>),万:&mut
Vec<丰>,){let 七=l.両();let 乁=l.丄(七);let mut 佒=G::T;for 乤 in 仲{for 世 in 乤{if let L::乍{x,y,..}|L::云{x,y,..}=*世{let 丁=C::from(y)*Y+C::from(x);if 乁.test(丁){佒|=G::丁(丁);}}}}if
佒.is_empty(){return;}let 丮=l.伀()&乁;let 下=l.下(七);let 傖=|世:L,万:&mut Vec<丰>|{if!万.iter().any(|a|a.三()==[世]){万.push(丰::令(世));}};if 乥&&下>=亵&&l.乄().伝(){let mut
且=佒;if 丏{且|=佒.丏();}for 丁 in(且&丮).丕(l.map().乊).iter(){let(x,y)=乫(丁);傖(L::亟{x,y},万);}}if let Some(丅)=丅.filter(|&丅|丅<=l.乄().亼()){if 下>=10*F::from(丅){for 丁
in(佒&丮).iter(){let(x,y)=乫(丁);傖(L::乍{丅,x,y},万);}}}}fn 俇(l:&mut J,三:&[L])->O{三.iter().all(|&世|l.乕(世))}fn 乩(三:&[L])->Z{let mut hash:Z=0xcbf29ce484222325;for
世 in 三{let(乹,a,b,c)=match*世{L::云{丌,x,y}=>(1,Z::from(丌),x,y),L::乍{丅,x,y}=>(2,Z::from(丅),x,y),L::仔{x,y}=>(3,0,x,y),L::亟{x,y}=>(4,0,x,y),};let 伺=乹|a<<8|Z::from(b)<<40|Z::from(c)<<48;hash=(hash^伺).wrapping_mul(0x0100000001b3);}hash}fn
佼(乑:&J,乤:&[L])->J{let mut 丆=乑.clone();丆.伣();for&世 in 乤{丆.乕(世);}丆.伣();丆}fn 佘(l:&J)->P<K<L>>{let 七=l.両();let 与=U[1-七];let 伹=|乃:&J|乃.两()==Some(互::亹(七));for
丁 in l.亊().iter(){if l.map().业(丁,与)!=1{continue;}let Some((丌,_))=l.仓(丁)else{continue;};let(x,y)=乫(与);let 世=L::云{丌,x,y};let mut 乃=l.clone();if 乃.乕(世)&&伹(&乃){return
Some(vec![世]);}}let 严=俏(l,与,l.下(七))?;let mut 乃=l.clone();(俇(&mut 乃,&严.三)&&伹(&乃)).then_some(严.三)}fn 傯(l:&J,丂:C,临:F)->O{let 不=做(l,丂,l.丈(丂),U[1-丂]);不!=亀&&l.下(丂)+临*l.丢(丂)>=不}fn
傮(l:&J)->O{let 七=l.両();if 侻==0||l.两().is_some(){return false;}let mut 丆=l.clone();丆.伣();let 佣=丆.两().is_none()&&位(&丆,1-七,true,U[七])<=丆.下(1-七);!佣&&傯(l,七,侻)}impl
优{fn 偉(&self,乑:&J)->O{self.侟&&乑.两()!=Some(互::亹(self.七))&&!傯(乑,self.七,侻)}fn 亳(&self)->O{self.仈>=self.limit.些||self.limit.乪.is_some_and(|t|乬::now()>=t)}fn
丨(&mut self,乑:&J,东:&[五],俋:F)->F{self.仈+=1;self.侙(乑,东,俋)}fn 侙(&self,乑:&J,东:&[五],俋:F)->F{if 乑.两()==Some(互::亹(self.七)){return 会;}if 东.is_empty(){return self.value(乑);}let
mut 侧=F::MAX;for 乤 in 东{侧=侧.min(self.value(&佼(乑,&乤.三)));if 侧<=俋{break;}}侧}fn value(&self,l:&J)->F{let 佊=八(l,self.七);match&self.乢{Some(乢)if l.两().is_none()=>佊+乢.価(l,self.七),_=>佊,}}fn
亏(&self,乴:&J,丽:&J)->P<佅>{let 军=(侾.is_some()||便)&&!self.二&&乴.乛()>=儲;军.then(||佅::new(丽))}fn 偀(&self,乞:&mut Vec<丰>){if let Some(乢)=&self.乢{for 侖 in&乢.仰{乞.push(丰::亶(侖.clone()));}}}#[allow(clippy::too_many_arguments)]fn
冥(&mut self,丽:&J,伡:F,乞:&[丰],为:&[(F,C)],亃:&mut[O],东:&[五],伤:&mut 伔,俥:O,)->(P<(C,J,F)>,O){let mut 丑=None;let mut 使=伡;for&(侒,丐)in 为{if 亃[丐]{continue;}if 俥&&侒!=F::MAX&&侒<=使-伡{return(丑,true);}if
self.亳(){return(丑,false);}亃[丐]=true;let 三=乞[丐].三();let mut 丆=丽.clone();if!俇(&mut 丆,三)||self.偉(&丆){伤.insert(乩(三),F::MIN/4);continue;}let 丨=self.丨(&丆,东,使);伤.insert(乩(三),丨-伡);if
丨>使{使=丨;丑=Some((丐,丆,丨));}}(丑,false)}fn 侁(&mut self,乴:&J,东:&[五],佉:&[Z],児:O)->付{let 一=self;let mut 亚=None;let mut 丽=乴.clone();let mut 三=K::new();let mut
伡=一.丨(&丽,东,F::MIN);let mut 伤=伔::default();let mut 乞=K::new();let mut 为=K::new();while 丽.两().is_none()&&!一.亳(){if 三.is_empty()&&児{match&一.仳{Some(仳)=>乞.clone_from(仳),None=>{偬(&丽,&mut
乞);if let Some(乢)=一.乢.as_ref().filter(|g|g.傉){乞.push(丰::亶(乢.丙.clone()));}一.偀(&mut 乞);一.仳=Some(乞.clone());}}}else{偬(&丽,&mut 乞);一.偀(&mut 乞);}兌(&丽,东,&mut
乞);let 亏=一.亏(乴,&丽);if let(Some(亏),Some(k))=(&亏,侾){亏.filter(&丽,k,&mut 乞);}为.clear();for(丐,亁)in 乞.iter().enumerate(){let k=乩(亁.三());let 侒=伤.get(&k).or(一.伧.get(&k)).copied();为.push((侒.unwrap_or(F::MAX),丐));}match
亏.as_ref().filter(|_|便){Some(亏)=>{let 傕:K<I> =乞.iter().map(|a|亏.估(&丽,a)).collect();为.sort_by(|a,b|{(b.0 .cmp(&a.0)).then(傕[b.1].cmp(&傕[a.1])).then(a.1
.cmp(&b.1))});}None=>为.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1))),}let mut 亃=vec![false;乞.len()];if 三.is_empty(){for(丐,亁)in 乞.iter().enumerate(){亃[丐]=佉.contains(&乩(亁.三()));}}let
mut 丑=None;for 俥 in[true,false]{let(乡,净)=一.冥(&丽,伡,&乞,&为,&mut 亃,东,&mut 伤,俥,);丑=乡;if 丑.is_some()||!净{break;}}let Some((丐,丆,丨))=丑 else{break;};if 三.is_empty(){亚=Some(乩(乞[丐].三()));}三.extend_from_slice(乞[丐].三());丽=丆;伡=丨;}for(k,乚)in
伤{let 偱=一.伧.entry(k).or_insert(乚);*偱=(*偱).max(乚);}付{三,end:丽,first:亚,丘:None,}}fn 仲(&self,乑:&J)->K<K<L>>{let mut 丆=乑.clone();丆.伣();let mut 万=K::new();if
丆.两().is_some(){return 万;}let 二=丆.両();let 下=丆.下(二);if let Some(严)=俏(&丆,U[self.七],下){万.push(严.三);}for 丷 in 停(&丆,倒+儍,下,儌){万.push(丷.三);}let mut 偮=K::new();兺(&丆,&mut
偮);万.push(偮);let mut 丛=优{七:二,二:true,limit:乧{些:儎,..self.limit},仈:0,伧:伔::default(),仳:None,侟:false,乢:None,伢:(0,0),};万.push(丛.侁(&丆,&[],&[],true).三);万.retain(|三|!三.is_empty());万}fn
偂(&self,乑:&J)->K<五>{self.仲(乑).into_iter().map(|三|{let 住=self.value(&佼(乑,&三));五{三,住}}).collect()}fn 亮(&mut self,乴:&J,亁:&丰,东:&[五])->P<付>{let mut 乙=乴.clone();if!俇(&mut
乙,亁.三())||self.偉(&乙){return None;}self.仈+=1;let 乱=self.侁(&乙,东,&[],false);let mut 三=亁.三().to_vec();三.extend_from_slice(&乱.三);Some(付{三,end:乱.end,first:Some(乩(亁.三())),丘:None,})}fn
佔(&self,丙:&付,东:&[五])->F{let 丨=self.侙(&丙.end,东,F::MIN);match&丙.丘{Some(丘)if!丘.is_empty()=>丨.min(self.侙(&丙.end,丘,F::MIN)),_=>丨,}}}impl 优{fn 兞(&mut self,丬:&[付],亇:&[P<F>],东:&[五],(乼,予):(P<C>,C),丠:乧,乒:&mut
亓,)->P<C>{let 乼=乼?;let 冺=|丐:C|亇[丐].unwrap_or(F::MIN);let mut 为:K<C> =(0..丬.len()).collect();为.sort_by_key(|&丐|std::cmp::Reverse(冺(丐)));let mut 亙:K<C> =为.into_iter().take(予).collect();if!亙.contains(&乼){亙.push(乼);}let
mut 亻:K<K<J>> =K::new();for&丐 in&亙{let 丙=&丬[丐];let mut 储=K::new();if 丙.end.两().is_none(){let mut 乎:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乤 in
东.iter().chain(丘){if!乎.contains(&乤.三.as_slice()){乎.push(&乤.三);储.push(佼(&丙.end,&乤.三));}}}亻.push(储);}let 乵:C=亻.iter().map(K::len).sum();self.伢=(亙.len(),乵);let
mut 乯=乵;let mut 丑:P<(F,O,C)> =None;for(乣,&丐)in 亙.iter().enumerate(){let mut 习=if 亻[乣].is_empty(){self.佔(&丬[丐],东)}else{F::MAX};for 伇 in&亻[乣]{let 丫=self.冇(伇,丠,乯,乒);乯-=1;习=习.min(丫);}let
乩=(习,丐==乼,std::cmp::Reverse(乣));let 俉=丑.is_none_or(|(d,t,r)|乩>(d,t,std::cmp::Reverse(r)));if 俉{丑=Some((习,丐==乼,乣));}}丑.map(|(_,_,乣)|亙[乣])}fn 冇(&self,l:&J,丠:乧,乯:C,乒:&mut
亓,)->F{if l.两().is_some(){return self.value(l);}let 亥=乯.max(1);let 伫=match 丠.习{Some(习)=>{let 事=乬::now();let 休=习.saturating_duration_since(事).div_f64(亥
as 乾);乧{乪:Some(事+休.mul_f64(0.6)),举:Some(事+休),习:None,些:Z::MAX,}}None=>乧{乪:None,举:None,习:None,些:(丠.些/亥 as Z).max(1),},};let 丸=倁(l,伫,乒,None,(None,None));丸.丨.unwrap_or_else(||self.value(l))}}fn
冉(丠:乧,亥:M)->乧{let 事=乬::now();let 伌=乾::from(亥)/100.0;let 丷=|t:乬|事+t.saturating_duration_since(事).mul_f64(伌);乧{乪:丠.乪.map(丷),举:丠.举.map(丷),习:None,些:(似::from(丠.些)*似::from(亥)/100).max(1)as
Z,}}impl 优{fn 冊(&self,丬:&[付],亇:&[P<F>],东:&[五],(乼,乲):(P<C>,併),(介,乒):(乧,&mut 亓),)->P<C>{let 乼=乼?;let 亰=Duration::from_secs_f64(僱/1e6*侢().min(100.0),);let
介=乧{举:介.举.map(|举|举.checked_sub(亰).unwrap_or(举)),..介};let 乹=if 乲.伇==亗::佰{亗::佰}else{亗::伙};let mut 为:K<C> =(0..丬.len()).filter(|&丐|丐!=乼&&亇[丐].is_some()).collect();为.sort_by_key(|&丐|std::cmp::Reverse(亇[丐]));let
亙:K<C> =std::iter::once(乼).chain(为).take(乲.亙.max(1)).collect();let mut 亻:K<K<J>> =K::new();for&丐 in&亙{let 丙=&丬[丐];let mut 仐:K<(F,J)> =K::new();if 丙.end.两().is_none(){let
mut 乎:K<&[L]> =K::new();let 丘=丙.丘.iter().flatten();for 乤 in 东.iter().chain(丘){if!乎.contains(&乤.三.as_slice()){乎.push(&乤.三);let 乙=佼(&丙.end,&乤.三);仐.push((self.value(&乙),乙));}}}仐.sort_by_key(|(住,_)|*住);仐.truncate(乲.仲.max(1));亻.push(仐.into_iter().map(|(_,乙)|乙).collect());}let
乵:C=亻.iter().map(K::len).sum();let 凛=if 乲.free{似::from(介.些)*僜/100}else{似::from(介.些)*似::from(100-乲.亥.min(100))/100};let 冓=Duration::from_secs_f64(僿/1e6*侢().min(100.0),);let
內=(凛/乵.max(1)as 似).max(1)as Z;let mut 乯=乵;let mut 丑:P<(F,O,C)> =None;for(乣,&丐)in 亙.iter().enumerate(){let mut 习=if 亻[乣].is_empty(){self.佔(&丬[丐],东)}else{F::MAX};let
偧=|乯:C|match 介.举{Some(举)if 乲.free=>{举.saturating_duration_since(乬::now()).div_f64(乯.max(1)as 乾)>=冓}_=>true,};let mut 乹=乹;let mut 偔=true;if 乲.free&&乹==亗::伙&&!亻[乣].is_empty()&&!偧(乯){if
乲.伇==亗::倚{乹=亗::佰;}else if 乣==0{return None;}else{乯-=亻[乣].len();continue;}}for 伇 in&亻[乣]{if 介.举.is_some_and(|举|乬::now()>=举){return 丑.map(|(_,_,乣)|亙[乣]);}if
乹==亗::伙&&!偧(乯){偔=false;乯-=1;continue;}let mut 伫=乧{乪:None,举:None,习:None,些:內,};if let Some(举)=介.举{let 事=乬::now();let 休=举.saturating_duration_since(事).div_f64(乯.max(1)as
乾);let 乪=if 乹==亗::伙{0.6}else{0.9};伫.乪=Some(事+休.mul_f64(乪));伫.举=Some(事+休);伫.些=Z::MAX;}let 丫=self.冈(伇,乹,伫,乒);乯-=1;习=习.min(丫);}if!偔{if 乣==0{return None;}continue;}let
乩=(习,丐==乼,std::cmp::Reverse(乣));let 俉=丑.is_none_or(|(d,t,r)|乩>(d,t,std::cmp::Reverse(r)));if 俉{丑=Some((习,丐==乼,乣));}}丑.map(|(_,_,乣)|亙[乣])}fn 冈(&self,l:&J,乹:亗,丠:乧,乒:&mut
亓)->F{if l.两().is_some(){return self.value(l);}match 乹{亗::伙=>{let 丸=倁(l,丠,乒,None,(None,None));丸.丨.unwrap_or_else(||self.value(l))}亗::佰|亗::倚=>{if 佘(l).is_some(){return
会;}let mut 久=优{七:self.七,二:false,limit:丠,仈:0,伧:伔::default(),仳:None,侟:傮(l),乢:None,伢:(0,0),};let 丙=久.侁(l,&[],&[],true);久.侙(&丙.end,&[],F::MIN)}}}}fn 偺(丬:&[付],乑:&J)->P<K<五>>{丬.iter().find(|p|p.丘.is_some()&&p.end.冹(乑)).and_then(|p|p.丘.clone())}fn
冲(乡:&[五],东:&mut Vec<五>)->O{let 也:K<_> =东.iter().map(|r|r.三.clone()).collect();for 乤 in 乡{if 东.iter().any(|r|r.三==乤.三){continue;}东.push(乤.clone());}东.sort_by_key(|乤|乤.住);东.truncate(僼);东.iter().map(|r|&r.三).ne(&也)}fn
倀(l:&J,丠:乧,乒:&mut 亓)->佺{債(l,丠,乒,None)}fn 債(l:&J,丠:乧,乒:&mut 亓,乢:P<仺>,)->佺{倁(l,丠,乒,乢,(倔,僰))}fn 倁(l:&J,丠:乧,乒:&mut 亓,乢:P<仺>,(习,乲):(P<C>,P<併>),)->佺{let 七=l.両();let
mut 丸=佺::default();if l.两().is_some(){return 丸;}if let Some(三)=佘(l){丸.三=三;丸.丨=Some(会);return 丸;}let 丩=|亥:乾|match(丠.乪,丠.举){(Some(乪),Some(举))=>Some(乪+(举-乪).mul_f64(亥)),_=>None,};if
僥.is_some_and(|丗|l.乛()>=丗){乒.end();}if 乒.冩(l){let 三=乒.丗(l,丩(0.4));let 兏=三.iter().any(|世|{matches!(世,L::乍{..}|L::仔{..}|L::亟{..})});let 仛=僣&&!兏&&l.乛()>=僤&&l.下(七)>=僢;if!仛{丸.乒=true;丸.三=三;return
丸;}乒.end();}let 介=丠;let 丠=乲.filter(|乲|!乲.free).map_or(丠,|乲|冉(丠,乲.亥));let 丩=|亥:乾|match(丠.乪,丠.举){(Some(乪),Some(举))=>Some(乪+(举-乪).mul_f64(亥)),_=>None,};let
mut 久=优{七,二:false,limit:乧{乪:丩(僑),..丠},仈:0,伧:伔::default(),仳:None,侟:傮(l),乢,伢:(0,0),};let mut 东=K::new();let mut 丬:K<付> =K::new();let mut 佉=K::new();let mut
來=false;let mut 亮:K<丰> =K::new();let mut 之=久.乢.as_ref().filter(|g|g.start).map(|g|丰::亶(g.丙.clone()));while 丸.俕<僵&&(丬.is_empty()||!久.亳()){let 俻=match 之.take(){Some(亁)=>久.亮(l,&亁,&东),None=>None,};let
丙=if let Some(丙)=俻{丙}else if 來{let Some(亁)=亮.pop()else{break;};match 久.亮(l,&亁,&东){Some(丙)=>丙,None=>continue,}}else{久.侁(l,&东,&佉,true)};丸.俕+=1;let 傟=丬.iter().any(|p|p.三==丙.三);let
亚=丙.first;let 傫=久.亳();let mut 丙=丙;let mut 傃=false;if!傫&&!傟{let 乡=偺(&丬,&丙.end).unwrap_or_else(||久.偂(&丙.end));傃=冲(&乡,&mut 东);丙.丘=Some(乡);}if!傟{丬.push(丙);}if
傫{break;}if!傃&&!來{match 亚{Some(亚)=>佉.push(亚),None=>{來=true;亮=久.仳.clone().unwrap_or_default();亮.retain(|a|!佉.contains(&乩(a.三())));let 亏=久.亏(l,l);if let(Some(亏),Some(k))=(&亏,侾){亏.filter(l,k,&mut
亮);}let 乚=|a:&丰|{久.伧.get(&乩(a.三())).copied().unwrap_or(F::MIN)};match 亏.as_ref().filter(|_|便){Some(亏)=>{亮.sort_by_key(|a|(乚(a),亏.估(l,a)));}None=>亮.sort_by_key(乚),}}}}}let
兪=!久.亳();丸.亮=C::from(來);丸.仈=久.仈;丸.东=东.len();丸.丬=丬.len();let 仫=||丠.举.is_some_and(|t|乬::now()>=t);let mut 亇:K<P<F>> =vec![None;丬.len()];for 丐 in(0..丬.len()).rev(){if
丐+1<丬.len()&&仫(){break;}亇[丐]=Some(久.佔(&丬[丐],&东));}let 伍=|亇:&[P<F>]|{let mut 丑:P<(F,C)> =None;for(丐,丨)in 亇.iter().enumerate().rev(){if let Some(丨)=*丨{if
丑.is_none_or(|(亦,_)|丨>亦){丑=Some((丨,丐));}}}丑};let mut 丑=伍(&亇);久.limit.乪=丠.举;while let Some((_,丐))=丑{if!儺||丬[丐].丘.is_some()||仫(){break;}let 乡=偺(&丬,&丬[丐].end).unwrap_or_else(||久.偂(&丬[丐].end));丬[丐].丘=Some(乡);丸.偒+=1;亇[丐]=Some(久.佔(&丬[丐],&东));丑=伍(&亇);}if
let Some(乲)=乲.filter(|乲|!乲.free||兪){let 乼=丑.map(|(_,丐)|丐);let 俓=久.冊(&丬,&亇,&东,(乼,乲),(介,乒));if let Some(丐)=俓{丑=Some((亇[丐].unwrap_or(F::MIN),丐));}}else if
let Some(予)=习{let 俻=乬::now();for(丐,丨)in 亇.iter_mut().enumerate(){丨.get_or_insert_with(||久.佔(&丬[丐],&东));}丑=伍(&亇);let 乼=丑.map(|(_,丐)|丐);let 俗=久.兞(&丬,&亇,&东,(乼,予),丠,乒);if
let Some(丐)=俗{丑=Some((亇[丐].unwrap_or(F::MIN),丐));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",l.乛(),久.伢.0,久.伢.1,I::from(俗.is_some()&&俗!=乼),俻.elapsed().as_secs_f64()*1000.0);}丸.丨=丑.map(|(丨,_)|丨);if
let Some((_,丐))=丑{丸.催=久.乢.as_ref().is_some_and(|g|!g.丙.is_empty()&&丬[丐].三.starts_with(&g.丙));丸.仰=久.乢.as_ref().map_or(0,|g|{g.仰.iter().filter(|p|p.iter().all(|c|丬[丐].三.contains(c))).count()});let
mut 专=l.clone();for&世 in&丬[丐].三{if 专.乕(世){丸.三.push(世);}}}丸}fn 冨(丠:&dyn Fn(乬,M)->乧,mut 乒:亓,俤:impl BufRead,侔:impl Write,)->Result<(),乜>{let mut 仑=佂::default();临(俤,侔,|伨,亴,丗,之|match
J::read(伨,亴,仄::侬,丗){Ok(l)=>{let 亣=乢(&l,&mut 仑);let 丸=match 亣{Some(乢)=>{債(&l,丠(之,丗),&mut 乒,Some(乢))}None=>倀(&l,丠(之,丗),&mut 乒),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丗,丸.俕,丸.仈,丸.东,丸.偒,丸.亮,I::from(丸.催),丸.仰,之.elapsed());兄(&丸.三)}Err(企)=>{eprintln!("plan: cannot read the input: {}"
,企);"WAIT".to_string()}},)}const 儃:P<F> =None;const 儹:O=false;#[derive(Clone,Copy,PartialEq)]enum 佁{侮,产,}#[derive(Clone,Copy)]struct 仗{丁:C,kind:佁,伆:O,value:F,}fn
亅(l:&J,丂:C)->K<仗>{冚(l,丂,儹)}fn 冚(l:&J,丂:C,凌:O)->K<仗>{let(丼,丶)=例(l);let(乁,丛)=(l.丄(丂),l.丄(1-丂));let(佑,仿)=(乀(l,乁),乀(l,丛));let 佊=佛(l,&佑,&佑,&仿);let mut 万=K::new();for
丁 in(丼|丶).iter(){let 俘=乀(l,G::丁(丁));let 伆=乁.test(丁);let 丫=if 凌{佛(l,&佑,&俘,&仿)-佛(l,&仿,&俘,&佑)}else if 伆{let 僅=乀(l,其(乁,丂,丁));佊-佛(l,&僅,&僅,&仿)}else{佛(l,&佑,&俘,&仿)-佊};万.push(仗{丁,kind:if
丶.test(丁){佁::侮}else{佁::产},伆,value:丫,});}万.sort_by_key(|o|(-o.value,o.kind!=佁::侮,o.丁));万}fn 佛(l:&J,a:&[I;Q],g:&[I;Q],b:&[I;Q])->F{let mut n=0;for c in l.map().valid.iter(){let
d=a[c].min(g[c]);if d!=I::MAX&&d<b[c]{n+=1;}}n}fn 享(亅:&[仗])->K<仗>{亅.iter().filter(|o|o.value>=儃.unwrap_or(1)).copied().collect()}fn 其(丄:G,丂:C,丁:C)->G{let
乱=丄.丕(G::丁(丁));let mut 乓=G::丁(U[丂])&乱;loop{let 丆=乓|(乓.丏()&乱);if 丆==乓{return 乓;}乓=丆;}}const 倶:F=10;const 儁:F=100;#[derive(Clone,Copy)]enum 佲{佇(M),乍(C),}#[derive(Clone,Copy)]struct
亞{临:M,俢:佲,}#[derive(Clone,Copy)]struct 佃{丁:C,ours:P<亞>,侓:P<亞>,theirs:P<亞>,亰:F,}fn 冮(l:&J,丂:C,亅:&[仗])->K<佃>{let mut 万=K::new();for 乂 in 亅.iter().filter(|o|!o.伆){let
丁=乂.丁;let(冢,侓)=偃(l,丂,丁);let 並=丑(冢,侓);let(凑,凐)=偃(l,1-丂,丁);let 丛=丑(凑,凐);let 临=|a:P<亞>|a.map_or(儁,|a|F::from(a.临));万.push(佃{丁,ours:並,侓,theirs:丛,亰:临(丛)-临(並),});}万}fn
丑(仠:P<亞>,佦:P<亞>)->P<亞>{match(仠,佦){(Some(u),Some(t))=>Some(if t.临<u.临{t}else{u}),(u,t)=>u.or(t),}}fn 偃(l:&J,乆:C,丁:C)->(P<亞>,P<亞>){let 丯=l.map();let mut
仠:P<亞> =None;for 上 in l.丈(乆).iter(){let d=丯.业(上,丁);let Some(丌)=l.亝(上)else{continue;};if d!=I::MAX&&仠.is_none_or(|u|M::from(d)<u.临){仠=Some(亞{临:M::from(d),俢:佲::佇(丌),});}}let
下=l.下(乆)+if 乆==l.両(){0}else{l.丢(乆)};let 侦=match(下,l.丢(乆)){(下,_)if 下>=倶=>Some(0),(_,丢)if 丢<=0=>None,(下,丢)=>Some((倶-下+丢-1)/丢),};let mut 佦:P<亞> =None;if let
Some(侦)=侦{let 亐=l.丄(乆).丏()&丯.valid&l.么(乆,1);for 上 in 亐.iter(){let d=丯.业(上,丁);if d!=I::MAX&&佦.is_none_or(|t|1+侦 as M+M::from(d)<t.临){佦=Some(亞{临:1+侦 as M+M::from(d),俢:佲::乍(上),});}}}(仠,佦)}const
倷:F=10;#[derive(Default)]struct 佂{傈:BTreeMap<M,C>,}#[derive(Default)]struct 仦{伃:K<(M,C)>,仃:K<(C,C)>,back:K<M>,}fn 伞(l:&J,丂:C,亅:&[仗],伏:&[佃],东:&mut 佂,)->仦{偄(l,丂,亅,伏,东,l.丈(丂))}fn
偄(l:&J,丂:C,亅:&[仗],伏:&[佃],东:&mut 佂,俚:G,)->仦{let 丯=l.map();let 丈:BTreeMap<M,C> =(l.丈(丂)&俚).iter().filter_map(|c|l.亝(c).map(|丌|(丌,c))).collect();let mut 个:K<(仗,佃)>
=K::new();for o in 享(亅).into_iter().filter(|o|!o.伆){if let Some(r)=伏.iter().find(|r|r.丁==o.丁){if r.ours.is_some()&&r.亰>=0{个.push((o,*r));}}}个.sort_by_key(|(o,r)|{(-o.value,o.kind!=佁::侮,r.ours.map_or(M::MAX,|a|a.临),o.丁,)});let
乐=|仠:M,丟:C|M::from(丯.业(丈[&仠],丟));let 偶=|人:&BTreeMap<C,M>,佟:&BTreeSet<M>,丌:M|{佟.contains(&丌)||人.values().any(|&u|u==丌)};let mut 人:BTreeMap<C,M> =BTreeMap::new();for(&丌,&丟)in&东.傈{if
丈.contains_key(&丌)&&个.iter().any(|(o,_)|o.丁==丟)&&!人.contains_key(&丟){人.insert(丟,丌);}}let mut 佟:BTreeSet<M> =BTreeSet::new();for(o,_)in&个{let Some(&偸)=人.get(&o.丁)else{continue;};let
俭=丈.keys().copied().filter(|&丌|!偶(&人,&佟,丌)).map(|丌|(乐(丌,o.丁),丌)).filter(|&(d,_)|d!=M::from(I::MAX)).min();if let Some((d,丌))=俭{if d<乐(偸,o.丁){佟.insert(偸);人.insert(o.丁,丌);}}}let
mut 仃=K::new();for(o,r)in&个{if 人.contains_key(&o.丁){continue;}let 丮=丈.keys().copied().filter(|&丌|!偶(&人,&佟,丌)).map(|丌|(乐(丌,o.丁),丌)).filter(|&(d,_)|d!=M::from(I::MAX)).min();let
傼=丮.map(|(d,_)|F::from(d));let 侣=r.侓.and_then(|t|match t.俢{佲::乍(丁)if l.下(丂)-倷*仃.len()as F>=倷&&!仃.iter().any(|&(c,_)|c==丁)=>{Some((丁,F::from(t.临)))}_=>None,});let
傸=侣.map(|(_,t)|t);let 傽=match(傼,傸){(Some(u),Some(t))=>t<u,(None,Some(_))=>true,_=>false,};let 俓=if 傽{傸}else{傼};let Some(临)=俓 else{continue;};if r.theirs.map_or(100,|a|F::from(a.临))<临{continue;}match(傽,侣,丮){(true,Some((丁,_)),_)=>仃.push((丁,o.丁)),(false,_,Some((_,丌)))=>{人.insert(o.丁,丌);}_=>{}}}let
mut 万=仦{仃,..仦::default()};for(o,_)in&个{if let Some(&丌)=人.get(&o.丁){万.伃.push((丌,o.丁));}}万.back=l.丈(丂).iter().filter_map(|c|l.亝(c)).filter(|丌|!万.伃.iter().any(|&(u,_)|u==*丌)).collect();万.back.sort_unstable();东.傈=万.伃.iter().copied().collect();万}const
倸:F=10;fn 偐(l:&J,丂:C,丌:M)->P<C>{l.丈(丂).iter().find(|&c|l.亝(c)==Some(丌))}fn 傪(l:&J,丂:C,上:C,丟:C)->K<C>{let 丯=l.map();let 亯=丯.业(上,丟);if 亯==I::MAX||亯==0{return
K::new();}let mut 万:K<C> =(G::丁(上).丏()&丯.valid).iter().filter(|&n|丯.业(n,丟)<亯).collect();万.sort_by_key(|&n|(l.丒(丂).test(n),n));万}fn 仇(专:&mut J,万:&mut Vec<L>,世:L)->O{let
傊=专.乕(世);if 傊{万.push(世);}傊}#[derive(Clone,Copy)]struct 众{俴:O,guard:I,健:O,傞:O,}fn 仰(l:&J,仑:&仦,亖:众)->K<K<L>>{let mut 万=K::new();for&(丌,丟)in&仑.伃{let 冟=仦{伃:vec![(丌,丟)],..仦::default()};let
侖=傭(l,&冟,众{俴:false,..亖},);if!侖.is_empty(){万.push(侖);}}万}fn 丞(专:&J,丌:M,上:C,丣:C,仉:O,亖:众,)->P<K<L>>{let 丂=专.両();let mut 乃=专.clone();let mut 三=K::new();let(x,y)=乫(丣);if!仇(&mut
乃,&mut 三,L::云{丌,x,y}){return None;}if 仉&&亖.guard!=0{let(伄,伅)=乫(上);let 仌=if 亖.guard==1{L::亟{x:伄,y:伅}}else{L::乍{丅:1,x:伄,y:伅,}};if!仇(&mut 乃,&mut 三,仌){return
None;}}if 亖.傞&&佣(&乃,丂)>佣(专,丂){return None;}Some(三)}fn 傭(l:&J,仑:&仦,亖:众)->K<L>{let 丂=l.両();let 丯=l.map();let mut 专=l.clone();let mut 万=K::new();let 串=串(l,1-丂);let
mut 乯:K<(M,C)> =K::new();for&(丌,丟)in&仑.伃{let Some(上)=偐(&专,丂,丌)else{continue;};if!专.亊().test(上){continue;}let 仉=串.test(上);for 丣 in 傪(&专,丂,上,丟){if let Some(三)=丞(&专,丌,上,丣,仉,亖){for
世 in&三{专.乕(*世);}if 仉&&亖.guard==0{乯.push((丌,上));}万.extend(三);break;}}}for&(丌,丟)in&仑.伃{if 专.下(丂)<倸{break;}let Some(丩)=偐(&专,丂,丌)else{continue;};let 光=乯.iter().find(|&&(u,_)|u==丌).map(|&(_,c)|c);let
且=match 光{Some(丁)if 亖.健=>vec![丁],_=>傪(&专,丂,丩,丟),};for 丣 in 且{let(x,y)=乫(丣);if 仇(&mut 专,&mut 万,L::乍{丅:1,x,y}){break;}}}if 亖.俴{for&(_,丟)in&仑.仃{if 专.下(丂)<倸{break;}let
亐=专.丄(丂).丏()&丯.valid;let mut 且:K<C> =亐.iter().filter(|&c|丯.业(c,丟)!=I::MAX).collect();且.sort_by_key(|&c|(丯.业(c,丟),c));for 丣 in 且{let(x,y)=乫(丣);if 仇(&mut
专,&mut 万,L::乍{丅:1,x,y}){break;}}}}万}const 倹:I=0;const 儰:I=1;const 倧:F=0;const 億:O=false;const 僡:I=0;const 僗:O=false;const 儗:O=false;const 僉:O=false;const
僝:M=7;const 儳:M=14;const 儞:O=倹!=0||倧!=0;struct 仺{丙:K<L>,傉:O,start:O,仰:K<K<L>>,亅:K<(C,F,F)>,伱:F,}impl 仺{fn 価(&self,l:&J,丂:C)->F{if self.伱==0{return 0;}let(乁,丛)=(l.丄(丂),l.丄(1-丂));let
mut 乵=0;for&(丁,丫,亾)in&self.亅{乵+=if 乁.test(丁){丫}else if 丛.test(丁){-丫}else{亾};}self.伱*乵/4}}fn 乢(l:&J,东:&mut 佂)->P<仺>{let 事=l.乛();if!儞||!(僝..=儳).contains(&事)||l.两().is_some(){return
None;}兽(l,东,儙)}#[derive(Clone,Copy)]struct 佹{们:I,亖:众,俈:O,伱:F,俱:O,}const 儙:佹=佹{们:倹,亖:众{俴:儰==2,guard:僡,健:僗,傞:儗,},俈:僉,伱:倧,俱:億,};fn 兽(l:&J,东:&mut 佂,乔:佹)->P<仺>{let
佹{们,亖,俈,伱,俱,}=乔;let 丂=l.両();let 亅=亅(l,丂);let 伏=冮(l,丂,&亅);let 仑=if 俈{let 俚=l.丈(丂).丕(串(l,1-丂));偄(l,丂,&亅,&伏,东,俚)}else{伞(l,丂,&亅,&伏,东)};let 丙=if 们!=0{傭(l,&仑,亖)}else{K::new()};let
享=享(&亅);let 减=享.iter().map(|o|{let 亰=伏.iter().find(|r|r.丁==o.丁).map_or(0,|r|r.亰.clamp(-1,1));let 亾=if 俱{o.value*亰}else{0};(o.丁,o.value,亾)}).collect();let
冤=if 们&4!=0{仰(l,&仑,亖)}else{K::new()};Some(仺{仰:冤,傉:!丙.is_empty()&&们&1!=0,start:!丙.is_empty()&&们&2!=0,丙,亅:减,伱,})}const 儫:&str="׳椮浦粜顯漏煵波螲〴ꁜ却⬖ﾊ瀄颡뷻쓓퟊㧉鵃ꨠ渠诡懕豐퀊틞ⴂ⦃맷꽩灹칁쿜埓㞄뾢ῂए蕰穱茄⻯逎黷䒌䝷㐺亮φ䨋ᢞꦏ㠬Տᜅ᷊Ⴒ꺬뱌蔆悸ቝ蘱ꅺ쏉묇踗榴뾵碴ꀊ˯᮴莈繄探ꉷ襩鋊㍄탊赍䮟ᳺ囔ᬡ狮죇ꥻ镵葛⤈齢⸫ءؚ矹쭐쨒걕钣有㔑畳짉谶漰᷄纼뜺剷Ĩ翾쳉鍞ꋤ`柫볘뇣駟氯襟弸僸洂౓먨৛罆쯙㒫銷驯Ღ꽖據䋉ྏ护뷨䌞鎡篻ꦆ轛ડ蹮ኌ팱眄얜ƻ㖪ࣩ樖讞魞컙旻ꯚ찧鳄㯹ť캹剪詨댯画帙᪒爠盭늓ਲ켃ࢪ琳ೡ懊吾᭹睆줾䡋獙㴉봂➜삜푎郆થ괬⿬ṓ悊ឩ堤湹潰੬뻹틫⭸耣ધᔉﴱ垭䯁걙ꊒ边氤Ƭử㵒觷쉴䏉宎患䭟숾嗏橣Ⱃ鼼廚鮒鍶ⷭ求㻅穻빃咤㸱皪䑲ﾃ穔︓컝됶㜰ぅ妼梩鮯ਚ梣닏謏척漥⇽阔ﬞ廧䋐旟昛ಉ⬉㤀픲㒒薑间砰闈䛌Ĳ올媯ᩩ泈朡㕵饚ו䜛熋谷➭쌳떾쉻暻䒭ꅵࣳ᡺顗䎞᳃习뺰⡻樸❲笞ẟ㩴⛐䱿뽆喞ﰘ袃涸泮Ḇ㕴គ＂₶㑮툀혣힓ᤀ繨ᑧ벳娘ⲧ렎⃽䦖˺ಆ殜涝齫ף茒ꚙ䙫ꤖ諓此≕봤∲㣾㹥팤ྟ펀ᜱ荬犅䊠鲎셎㯢똺㣫쵵ⷍ绕뙁ඍ㾞톴骨Ӛ널㞼쫄貶㐍ᘇ㼮퓌㨚婠䦇⩣ǜ႑譇瘺䟖煦䠷۠ђⲤꬣ镯挎䒎좿ᙼ㷹꣊⮐槢뉷ຣ힥䶏ꄈ睍Ꮷሮ䎽㩭굗彦橞䆨❡ᡵ澭䭼ꦅ宒鐸옖回雸岟礔錯Ż⺾⢸꾻䪖턉᧟떞醌ꓘ힓ⴔᒒ鞙睼쥟ꐼࣾ쾄Āħ؁몱▏ꄧ䑎㳨獼뷮ꎀ찿ﰈ厓਌珜ⲵ啫뻫灕湘ⲓ㜓曩ẋ燛絣瑭㣽鳮〮羌鏥∶˞琓੆걄⋰㲉ᮩ햀涣瑏渐骩᳦谊뽬⾅浇થ⴨Ą釔틯ꁶ캫㐜㇓Ό灕妚ꎆꁦ袈粹旯䆿鎮矛뙰첦䫳ꆍ薿馻Ⴤ徚ꁍ窳ꮌ轞ɕ⠸ꗤ䷸ꇈ밙ꌭᚈ꿑헦碗୞쟨ₛ㣚援篴⃢㞠⿐崜쨼△쮿♌ઇ填ċ깵莑퉜娴凌쉉ᡆ紐惲Ꮷ⛆筄䆓ﺳ磐菀ऀ簉ܝ豻꧿쀇瓢ᙄ╸禗䊅ࠣ싈벑㪒ﺜ쾵흛岂ͰⷫԊ㚘扙嗝⦦蹰뎄ꖤꃱɖ泡誳冡韬嶁礀㙐ﾷ졗ꤟퟚĊ⨈쑭៽廆喆旮燔ⲳί枖㪸캔啟㔶ⲉಧ밋쿌펍搒캋洋轺膹궯⛏턥褈俚㺱┷݋䠧꘢旾쎜鼾팅뒎䫦怫풴씰杼眸礤ᥐ뗌꛶͞뿸㋚孃衫ｭĲ鼀䳖䩎캢ꊩ耭堠裶᠖榉灾뿼楎ⶦ⟭௯쵍悊邷鮤⊝炭卺ີ噕뷯뛧뷴뇔ᆼ艆줠䞓푱嚛䱴禿⼮燨天䡘ꀀ뉙슯왦哎꘏✚寷枘圫꿇┫籍㒆Ĕ妰㤻뵝霂Ṻ뇔숌ų颃ᦣ돶꘣ᗲ㨰쎕䕉ⓥ⩕霂ᦕꊡ齾Ꮆ઄ɺ觢쮉缯因蒾㩳㵟䲤悵쒀⏥ओ泀ⶲ돦瘩葑點獇蕑걱嚆뇌찿땀滐鼁ӀƢૹᡂ⫈稍理䍆狑힊쩳䗁쒏焿ⷐඉ혖㕟ﲌ枠极養䝕믩臘熎籩齚눳氁ꞩ링쟽珨㝐ף湑ꆜĒ뎃덟该覕呋竹囎ꕎ㈕倭毒嚁䏠ﴹ鑺퀘᳟䟓渺䪁懩Ċ侂췴펡誂萪ⶅڷ贇枠ﾔ帺阷勯銫릅붸ᝢɳ䎛腓ƃ⇉혵倚鉄龚┨曞肛ᬊ洏횷䀷璟뺽픻躔탡騂諯㎂犍ឩ륃㚃낉皕엽멽呐嶦딏掠伎罹芸˦ᙎ咙ぱ䟹ਈ苕迫ⲷ爭ﭽ뙿롏ﱽ᜽ⵉ晚ޤ偤艹꼈숹⵾൓ྠഡ杁㩰㩓ꀘ얝愋⓮휦炘Თ㕑溞Ʋ埓骣㬋࡚༙ꡯ彵곘ఔ၎誌뤻鰩톂ꦢŦ螠哠喐붗趓鎚贰ᚒ꠿扣桃䔿׋쌢뜢녢떯⾤乞ꓺ廙橬視秳亠㶲金띅绒ᑊѰ푿鹮牱䶠⥌Ɵ뫲塰瞽ප譓곽龄㈚ꍈ洱ꠊ嵂妩擿㕊钺摠霦᥅Ċ揗荁㑕ὒ婧勉뇁⤡퀁὘絥闅譡ቜᒴ耊隘顑솞溣䈧喐鐡具怉ㆍ䄻↉氍᳕巏㿀锵⾺畝ﺓ㌘ﻀ䀧政塱鵭뱲瓬퉩꫄庙གᄃᅃ挂饼ᤵ䜦㾎힂ᵠ໛Ĕ俦孇囬酵赋ᦳ줰⠴ꯐ錂祜歍᭍튓혀뚠⑋乷ᵱ圤屌媇ꇯ頊䳞♝耥朁❨じఘ⬮ʑ᎕ꬦ交ಚῧ鑾氭䯷鿭퀤념蕿䧾긏嬗ᢜ獚ሏ摒休ᑫĞ睒ⶲ䉮䁬䗹ᥒ셐ᅉ㨓驽ﻊ鯞砉铏埱ꟃ㥋钳돮㰪҃ໞ흿運㈩⥴鑸嬴拽㒽髀麶⢄왬䄫孻㫷ഀ蚵揟邏ᣋఅ訤樌遹袎询榙걒啄퀚㧰襄⹟ɮڦ嵍슾ȹݰ晣毁Ŗ貱跭ᤁ臝㚋術紧득㥽੾軌๩빽깜ᤈ竾䑻橣౗帉欞팵趽삸歳灙ㇵ䞜磖長熱츊鹫઱↞懇䪥◺䒗㳆ꀫ㸢뫩⸶똤粦ࢉ進뛘裡힭Ǟ껝걒箁줊뉽恹陊丬患㠇痖⇊탔誉욯⹨밙뵡勘Ƕ㏝쬥씪爍ﱮ뮫䔎ꩢ抾묡薡涅氂䅄栙⫊㵮蜾㠃牙埯ꢤ⁆띏伴館犽혌꒕㰠봽栺횊觽숐䗭뿝縅䄑Ċ鏆䢮᛿凚懅ᔆ㺮捆嶴༂쌎䉕ʹᓛ勅ᵝἙ噰䖛셷ᜅ㺐汸番⩜⚘젎叉䗹腓ꞇ퇝늿軽ꭢ궰➋헢⤳戸햖峛鼫乑ㄜ妐韍纏ﲪ涊世뒼Ọ靭顭ྍ㚨탩ㇵ돇ƃ늭ㅝ稷Ⱝ┹獚経쥩ꀥ헟鈚ᶪ푬ᡦ䡨㊕㼤೺鲞ꢵ뙈Ἃ熿첁⪌ޢ杢魖兂짼迊欔ﻩ蟢洴䞈簔皽槧彲澣擝镧欭뽅鼄䕈뜷᷺洇ﳱ愘䂛볕ሦ㿷蟶鹓䰽Ĕ묳眷Ř䫦䁈㹼Ⓑ牉梩娮ↄ뒊囶⇷꽶뫉韭睥읷썊謣澻쳩ச㤂늢ǀ裯巴돏胫囎돰캎㉥氫籬ꡲ澑唙蓮뼏얳ꮞԾ➍뭞귭襗⨁⽜亼黮睾锗ꘗᗝ憎䚃䙕㤶Ğ硛Ұᴋ됲쥫矵鸬䫂糮骶⻬䡣ᢧ驄ꨝ䴊ࠒ爋ᜎ侢悴辧添घ惙査턪칿圐筢ऴ㤟䔬륿ꛀ婾銷诰렡奥睛폏宣鏰맭ꬠ渽欈ㆴ帞ባϷ寰郷䄯픞牭ᙑ붨أ딩擾夡噻㢷뱜漍緫㴪⌡並䈷덆ꑥ苂獳춆ힽ≞适딉咛挘鶳뵨﬈゜ᕯ㯮넰⼗৅䷱Ꮒ稰裴키賬栬옧ǥ外䓴㸂ꆐ毭ﲺ磐⪶몞ㇾᰊꉘ஍釋礻ର還境ĩ坵ᵬഅ▋绳篓ꃱퟆߟퟳ넹駕챭騛규嫤ㅮ듨뢠剽媡㞃넍뱅䧛㙟洄޸㗴᜵헭귎㸀폂蝜⇧减뭙빻뢐꒽쀦厅뛑쬑鲌푇㖅࢐㈼듨흍릷⵴졺劆Ĩ製ජൽ陾킛娭ﾸꁎ玮뜌癙缃童໘输溵⋴Ⴌ갟ﱖ㯇烘飨枬⌿᚟䀅䒡蚽䂶㲂高₾㹧瀣ࣧ荋䐩둙觅鹛鸭霒㺍땭齍៓孔뎥ˉ긡ꊁ䷌ꨮ擋䥁ǞퟘĽ쵞捶䳁墨Ď矠૏䑣᠕畋鬋槻䳔紮秠鬆閊ᯋ䣿ꝟ散雟鑀㪚琱⚰鍌⢲楋謯屡䩙됟ᢊၠ躴嫛鏆삟★୑罭⤍˙ꗩ巔ץꛘ忶ꪧ騅⺠㆛ᘧ∐凋Ğ睒蘀呗㭚ꑍ飡渋눾둈坛㔨褸ⴙ轖긺赲봇킏⮀⠡極舓鐃⺗⣺蹱欮팁쎀꣘뚟尊䖈⯀౉哬컐贆䎖톏࿽澈财⬾羊㪷钼蜝繼↰꒨ꪨ尘┎較懻㱎Ğ뇚ⷄ栈쯖冬鋰蔈橵♙䟧ƀ煄뵏ﻊ䎑㪞숾鸥垸ㅃ㙭᷽ﲭ늑谂ꖎ鈌㭷ᗬ蕻훢털ꉼ쪕㍂줾왐瑍篇笍厙〧⮀䳋༞픨悙ꎙ㳒큠䴞厤뭒㓤콭붴߂躺爬␨酫ⓟ䒘꧘錋흇垸輻퇙筂鰞ᶿ⎍味豜Ⲫ궤᭓黫ྂၝ༷鮅ⱹ懞奈䏪衶惤⩤␍㣪쀇쩔湃攄崣ꊮ䙊麏䝠携ꦋ蕋䆳鯒憾譆襚잯땧룗䰵Ċ侚騳⯰謝ॼ駕ꮦ폽儽䓢퇟Ἢ疖평늞躶廈㇅㾽㥭⏦൥楝짊峝껅꿙飃ꩣ⪨랆澰⍞骐䮓믔척띎ᙎ稢؇ഃ촥㔄ﳰ䧇格➰ບ撩༱͕Ῥമ劘㷲パ囫᭖▾㱦ෑ튛馎㑢종︰韙퀏㌢븣䇾聆襆觀뚓짖㪳釤ꦱჱ稙䍣黇錓䜡橂럽讁碲ʮ㏷좌ꃟ첓崶燝쳅ꭣ꟦㻧収햁ꧦ됚鄇咷૘ʁ鲹ो鐍周慧灢簍㱣餡쾚⚫갲銖̍媞ⴹ뫴㫤뀡絠්則ᘼ峈䪨쇁ᔨ줮紶띎著餢朚ዽ띚삫샲雥纭䨋涫䄵ᅼ뽌吋㝍袭ꄳᘷ⸟嶿䓏⒢ꕤꇘ쬽栛祯Ĩ齝綱鸕엁昪勅폦娳톣竰誾ꊫ걨왱쁎픾ꇆ톀秹௔䛲Ϗ澧姝᤼僳椐帀ീ蝛൯㝗✨㑼卟涍쑞杴싹㡶톿杈翽ƴп㟆ꖿ튤밻墔䍵♘ꟺ㊘玳觏ﺫ쥂湔亼Ƥꇐᇚ驳씜ﭞ曝ഩ嬳薚ﻓ樇犎앐廽᪛⑌簪띶嶡渄ḯ⬗錹샤풜⿸㚂묒䳄ⲗ䌅㊦黩儅ॼ掻ℝ蜑㽒Б혆ܷ蓩᫕碭⾾≡䶘ᖴ첊ҷ䞌몞妼휆ꕲű㉣뼋汞苛Ĕ俩穨贞옟佩ꌁ쳍鰿㲴럖賶ᖲ쬁壇ꦧ숍鴲┇鎷⌼뉫囆︃졈㋈ⲷ唬ꘇ鋾䫗ꢛ㺇疯⡇梖澷稅욟㉳৵織뛖ホꖾ骎䲺蘭灖斏목⫌ऍ앩昁Ƙ觙畻΋雿᫗ꔃ嶐⒥￧襱摒쭳䝞뼝瘙ᘅᰠ﨧蝜큌蠏緶⤬봭䐡䱃෥삫뎖햄븴㧇迡忪뉺앬⚰煃ഐᷝ휰膦뀭厌珈ߧ켃Ώ᧯ᾐ븻ğ畆蛜ณ༳宫ᆒ鳟粜⟔ご蜵ⴏ̨鰊姷挊荰囆廋ㆁ퇼﹍ᓭ쭷泎潯都⿌忨욎儉쓓᝖泳盘봧瓟帔嘟⹲╷뿤䌶顝餃藉㼸깤⸅⇣䦜Ⰳ땒ӕ惚磖฽ސ៝䆰넣施땉尋欯弛䵅懠垩쨫鴂㱒ᦥ誜䏆緭磫㤆ᩭ䕈羡粿虓麬뗅ꓰ㧺ർ彌৚ꄊ啛γ兞붘碒̗녡칪퀚竡닖゚齛౓ꦉ솊坻᜙遍㼣銂◉ἝĲ올嫔쯫䶏އ醩俄ₔ녰骨䀑鼠퀲뜸⽵㋦쌽泄䁷걀慡鉌列讂쒏ᏹ䄲驼憷철﮵⺢硖ꖁ됊笥廚쪹씡拵諶澈楋庯襾玏硢ꨥ׶쵏딝훨涝Ỳ㮨挼瀌뛓全縘Ĕ兾헆굊⢴籁Ͱ筣瓢笗꼎呣➤橦훣ᇗ噫닣䄤楢뱻ⱘ휕헙魻䯗璿㔆颙ᓢ䱳⯗쉒籥᾽텨끆얄䱪혰㬴ꗨ⋉崒컂໾汨鞟㬤챑䨉读䈻輂ᵝ몏˛뎔膤꿓ᒷ죦㴑⩆墊儙鴐몎滵ꯃ㹈茏찙终褋僵◓隅鼿뢚䰼攒쭙옳騤趤⊯ኲ哣꾐嬺樀ᔖ뎧魯꠶䒽耫簒㿂洁㹴䥢酄﫳啭騽爝隯큮ࢦ⡠Ċ넍ធ樳릕术綢︩ザ뚋ꋥ猺谙말ഐ漫ᇰⱓﯙ芛晰赢Ą熡Ⱳப▝ｱ萨跕༰쭹휍趦ᇩ䲇㬎핗ｯ뿎鵋껢쵹ᵍ뎸襮㬠尨뺅ﵪ톼र액䒇燜ퟕ鈘쑳ăᚽ잽冋爿ᆟ蠔申眆뤏㝏삽◙諺殳傗噊鵃뎆ೋፓ묦뼃虧홠剱ƌ餳깒ࡡ鷀Ǉ↹몗鯴グ૽⌜鍙㶔廾ᤨ਀菗㹤㲿孆龹⋁㢗碭㸻곢䩡賙࡯᝝”귅ῧ㣾竵罫孍땴⭜툾명⨧ﷸ郂ゆ㱔ũ昼㱥䘒甋꘿绻布曮鼀쎤뜍낒ᄿꉪ鼳ł鱟䄢ꀉ兕ꍻቺ仁耱⧤㱾훩㳮悆⍙瓼뺼꓁ᯘ᭪濾頺掜ㅬőĴ㬺쩢䍗ᒄ㬔娙䶗寜퇦רႭ䧓띾䠈≳ⱕᥜ흍骕▥ἵ㜸䕹懠巾ᐔⶤ扊쬏௏ᜑஒ䌰눁⾞䢗彵훝塛װ怂鱍鋊鼦损ᖇ몛찥踁쪆틮䣿솆佁⼩뀍⌦Ġ栜錮쀅挣Ⰾꙛ秭竳蝓돈嬎ศⱈゝ맯뤂㤈‘㫔ᐖ畨㏐䡍拰ퟴ⢒䬗ದጸ浃ྫഁ弧䕡幘ꡐ㡡廴䉊ᷱ亱㻊艊᫶ܶ뼌췵ꂦ橴濭Ⱉ버㉅빗돟࿃嬨Ԝ赀⹫䰶뾘㮞菽伸ⵀᾷ祝㻧ｻ籼鿯쪩瘾ٹ秹嬳ᇼⶎ쎓ꋽꎕ㌩캿㈵㵂Ͻ胅￠嫤♲텶驫는꺗矷뫮橤ᎏ䂢椛䯾傿偽Ỿ嫄釟ᥲ甩謥땀₶痍葂♾쵈蛌편̀藣拫蹀톛召ⅶ㶏䜎䩥ೲߝ妚㓵渠Ḋ릓꜏౐뛲悴㽤ꗤꦝ퇨멐ꙇ홊揵ܴ跬㪝舓䃪⥰鸹廪细儀﹦朩䋙︊숞溤꽥뾂仉㫖㽮ᒀ룏뒉毀額ㅩ☓햋ฤĪ咮댆䊗⩁ꄶ쵪䋫㴺閜◆왫滳罣㼴ɤ竘髐檜갖⊃꒱ꆤႠ㪻皘슀팰難ầ㕌睉쏧㱍ჷ姶୯姀窷ຽ耭ᘽ⌠鑦쀢霪倁ၙ췞츃㞑㶠醯Ĩ䮼㵓⿍ޤ᳴ሗ槅︸攸ꏽ⫧庌᩿⧲怹竿䤂㓨䙲꛿抢郶봣执걇왴Ꝛ궸似끘釡膅䁨ሶ⫺韑ᖹ淼즪㯻兛隤灵츂퀝ᜂ턣相炁팤뚴扦囫Ĩꢊ喞饈瑸䗛뜂೩苮斣㪇ᐜ縒냣쿳啲撶㕭郾활ᘔ출懚戗볻駂걶輕٘ۛ旟ශ꫼癔ఀ彜겂雿㩲납臂ꇥ칤ᜥ㐹睕剭︊慈ކ듒蒦Ү쒝쒀⨕ꗉⓂ談኱꛿䵴Ė㚜ʹ紁䐶槞㕁쫄諿㉣孿ꆦ궗夙肬斔ﬄ辀ᢇ瑫Ⓢ徳稗辭嚃朠馽⮧匭ꬎힾ㑩⥈퓘瘺ፊ녧䪍쯂쪡쩸萼Ჯ抇㟻ᇭ᭢ྭ笕靹엃서⮮㓔텚袁⓲ᒒ졗Ĩ黁텚콰旓䙏姵੒䵖⢒桳톼릮蚂鑖䑥薴ၾ씖묚䔋ᱹງ竽럤ꀲ㕀‾놻⽨ݡ岗铏ܻ耽맍ⷬ쀐叹䶻侚腺㉍섛葠ࡽ蔘㗑㾵侅紹끺〺೑哔얬೜ᩀߵⰽ뢶㱺㎐掗滣ꥺϳ誐鎸ﯔ垅ᾳ呑ڹ㙑⎎要易鈜赵轍䦠瀫춓魵袖﹪쑟篎ꑪ㛦鄲䗩쒞䵧孴䖰ꀣ蒐蘺饒閤᭫ᚦᢢ⫝̸蟕昶睫耧胇畠Ĳ욄⬓칱郸䵱᷁ꔷ䁢⢐๔ﲶ슝秓嫌⼆彁끾⊌轂눂下不ͺ뒆蟠풂牝릹隡뚀芖混鍠酃䎐℟㛅✡ﲡᾘ⪍뇮物瑴源ਹ彠Ꞽу㰗❘뱶鑫槣Ƈ몢ꖩﲤ쎡㦩៩᭤䋖䃝荾罆죔镏ⴡ梜铓␔萵ꦊᦔ͎豊㇙銴㿿脮髞⑦銣羸部匽橥瑴垉䓢齦撎랚辶ￂօꏡṊ㥪ⶻ⟷扈ᥭ뾾얐澢〔㍅ၶꭴ翊ť俾皇硷ꖄ갽⻅튶ꁢ䁶襇涳獭灵턙榑璼兀䡃宀福ﴺි⡘➑ᐆ鉞숦妌쾡뢝舘☚ￎ콋菪䯤嫹⼮刋甆譶鄵ތ㍘⦞怿寕쬋迍筬쉽虯ꉭꬷꃲꝃ去ꯏĲ옭⧧녳禪ꉲ斉нݪꎍ膘睞㥉勴귥ŧ쟃⻱琙䶴ⵣ䀲庈貾Ꭼ닾眐蛯㣿붺镈昚꺰攀剢頻ሴ킛벼崝郋憜쀭ྟ侪㚌퉪탆ꪍ蟈猲塞诘戥韔Ĕ倕䬎ⳉ㑙ꎊ糃퀠콠逍ᰕ륝햫䆩㔚茩徇೘懈Ꮠ߾퓛떠ׯ읹膘谲ɳ㲼⢰屢в榵Ｃཏၐ籴爠务뽈掏㏳蜶妸杴뀻標霌੉࿁좬銕ҙ價傯濨䴺鮗畏䭋蠅Ἣ릷썾㞭麆켔ᮖ㖉ͳ᏿㹩葐枃좢迉䭃옙赥य귟鎮㘛ꞑꠌ怢ؤ⯔셃揽ḛ鸃ﶀᕥᛎץッቃ擆ള㶬攗륃峕㈕➥垧왚硐Ċ⯹蜭伢껷郣䒘殕욻ї⋻꾴٩챊탪茟╞⤽腍㻤궸픢쒚妕囇늱廪睡䖑벧ڮ耉❶븭጗狧믟淳ᏹ๳돸⳿ꋑ홫厾慝歇柔噻閆燭씑⤘媧͟ﭢ羀ɳ袄♑㬒짦꣇旇䥤袷琍첧験⭝ԇ瘛콝禢焧踏펖ｖה㑗㵑惼ዹΧ먹顱䏬⍶ᣵ机뒺蘝줙塱ᒘ祩쿀穟➻ꕕ鞜䠧ᑅ뷪뻢ㅈ葑䭱띹鵞ꨞ筚㶤Ĳ쥌䘛䝸䦠喝Ꞻ縓徕䫀긎㪅⻝䔳亱▇ꃣ嘊⿺肉祘垷ↀ嬀귲髎͓牏閾탯ゼ೒拉灪✶绐磨姇ꭘ쌺껥耾ꚲ퐀ɀ練骘優弞쾃副셡訧❸묣ߤ塖倝︉꽌쯭맧㯕埍㽴﮻욅ꓩ䟴⹞俞긮咉腀쓭帤뇈薈趍봢쓪䯯랤뉨할텔壳ꩆ褴얷຀렺㤳⚣떫칝靕㴦騪嵉ㄬ䨋秡꾦䯣咷溾ḹ䕩彿컆쾡謭⃦Ğ瞂ﻄᬼ쉲阺᝱ሒ玊뀙틶똹㋬軥ɀꪅὑ嘿巃の皰윥㕸⧊廠呎ޚ㣨ﾧ㼧횰ᴍ璒᪇싒묣㛹玓쀝朐렣䬜灯䕄虍俢⒇狞䔗ퟄ馄輁䶍⛧Ĩ鼛틜㭳㋹ⴓ횺椮Ⰹ吰ꈇ뱼拓ថ≀㫰齁ﾈៀᥪℍ괍躜䈬㊻놳蜾⧆洸銬処㫛鉿襉㨗탟仆웄꣱⠰䛆ﵱ櫰녟돧슗ᑃ盦ၑℭ餣︕ⶺኩ⠶秲䌯抛Ĳ뱡䞂꥛·ﵨㄯ껲ㆬ覵刱轇㞋叡ꦮ薯㳦ᴂ伂칹㽛ඃᠫꅝᜊ璤餏ﰴᘗ඾뼊꓇㻏冫䷣穃鈏醅உ옽츝ꖹ궼饓酳㻔ᨭ笂ঢ଎짻ᣏᡸﭕﬗ껄ꭲ႗Ğ睒鹙㞊ꛎ쁒ⴣ狖簄飛✀茜籋篇оⷈ಍ꥢ͜剎ᯑ䯨ￕ貃捒雴웯㾘ⴶ児팦쵳놰ꑬ鲻岩ꎮ䬔쯜衏긠迿굉䠮郲顇㖬釆㛇ᩁ䠳먍𢡄ⱘ蝧䒏ȑ旂칞㡓䏤쪟耤葸㾗ﻐ褐ظᗂ挱ቒ愁㡾ﲽ憎늂徯䖛Ὥ㓽탏伄ꭗ涡ⅉᾴ藚᜙羙਩・紻土ḿ䓷菻䔻뀴嫍㠞܀ꯛ㟨蘐炉宨ᴃⴙ柗䈿Ĩꄈ鳝筆ᨇ痀㯳솧삯붜ᥠ牀硑揬燭莄↨뢰雍兦콊镧哬ཀꡗ쇆券먢뼒伭麵燧〙矩匯鼪䶅፮⯮䒥뢘࿰껜僴㺘腧ゃ샜첎䓻贏嗟柩遜ﯮ⾎봾菔ĳ鱄髣凃ᄧ䙫㫓ꆪᙉ慭憕ꒊ貮鿨穀叜隫猺ᐪ悂㙸᫵尝햊㒏⛫뾱涫颉林吃⺃ⰱ㺇魓뫪料밂史斍뙴ɗ爾၆Ἳ鏫炖᝷槽㾷晄ෙৱ崙ᙾ죜얪Ĕ冥넰␭즕씺搱ў㍱赬䲣峐咶༿釃㣮璯硽䔦冫ꊐ⏼繵ܒ㹨뜧披潷퇀뗊胒섞秋餡㧜씮๚蜫피ⱷ唗㼽ꌝ癋푘尿쵧␋唚녭〚ㅜⲻᔯ좢蓙俰稦Ĩ麿䣟ꍟꞎꂚꖂ懲ꂯ㒓씘뎂ʬ᥸뮥䄝벚ޣݖ褏͜蔥㗒偻뜋熴ꄬ抦㳔ᗨӽꬥ猳杕홴曁烿蠹ल驝ᆭ鷚慊卆Խ扣漰㯃ꔦꤸ戜廑褵惵ꯒ⢛꧲䳞벝튓Ĕ俥⛔ᇞ褛脈服啀菇떢憍瑍㙷褆왹軬쭢殄尹ꌴ⟧쿿ꄉ塜̚蒒㬗⪚猌ᢔ몗̚ꀬ⩚츜ﰧ콱틛땭ᔑ侶䏖悪犋迓僘⧿䊣慱鹟콖랞ਏۆ䲼儦逤﩮홪荁Ĩ麿鶁耷䭲阕邳튑䦫㽆痠䨵蜴⫪ᢍ춿悎丕뤦榏㑼抩ຍ骦䵤ⴠ새啉䭍諝ﴪ폧蝒٧ෘ鱰꿊᩸㓡弜㬿驤혞䚯폟的艩넟藵햚﯂甥ꀦꟉ醼뙯䟬뾆彀ݓ䝎괟唁췻䎦Ꝝ柑흎凮峁ጇ냶냨ᅲਐ⚳덣ﱐ１ᬓ饒뺘ഽ䄑貺⬐Ṉ瑈趈퇁ㅻꎜఎ뤇劳Ϋ兟岓굌뽛є泥䝥鶣季쬠ꠣо䦌䝖統ᑰވ殘ꁆٮ搁ĬꟄ屜므揋䥵똬甊飼폇볍徙థﺼ寚琴谗⠔쟹俢䰁涎あ倳̷ļ꠲阊鵳宓ꀫ㫪˳⦪Პ䅠ᵺ䤺竪䀙쾏ꊛ鞒뒘᫟Ģ慙瘨瞉珮顁뼴ヲ哬Ĳ올寥脽拉쫻魯㾭膕▍銰䆊䤕쌶﫪褵ꘟ甧鑩巟杯癙垶㧹↾ۏ濪惮㳍쥛ꕆꡅ픝ᔉᬤ忽៘⌛쵙풤ᴐ匥⭩ꟹ᤭쪫רꊸ띡慙蟶⒭羒猄௪䇥鞩꒜Ĳ옳稻ਉ＾ꄇᓴᷔ큕伭䰇殉耮㩟庳༟⡍ꛇ᭵渾錓ླྀ唃駴ﺓꊕ鸤갍Ȧ嗝읎僳䧦쭁맱曏ᏻꨙꍞ瀱覆䟁鯦䔕Ẋ쬰ヲ긮里⴫媽謖了把尒㿩壱ꔶġ閬ᜂꊄ展䄶偯蚰ↅ뇻Ⱏ贍彸萓笙ȳ毚伒诖녖悸烼⺴ﯭ쀶ໟ᩶윓옼팕臧略宆뿢뀨좢ὔ駗໘㙚䠭챑磊왌砜ჟ轕闙乃ꚅᨔﲦꙜ茵᮶濠錡쮉蠡ĉ岪ᩇ柚✹⼊᮷姬︡诚㷎菓뤦霙崙駣腥Ὣ˱媩梎↿ᬜɼ硱餱嵑ꖼᤩጟ飫툰魕曋ꓒ笟画떊긋퉠哥웋ꛅŕ⻜톟墲ꁱ쌩뉱띹ꦦ穕苂걋⿻熥ﰥ־霿꽑겷ᗲ圀遷ꎈ뢞詵᧗䫒뿑릘ꖷꂶ鮂㪌黺툭ꆵ샂僲࢏벗쩊薏䁭쑄㲨ග〯쳏ꂢ鱡軖왘ⷨᤶ퓽㮖ཚ㠡煪ḯʗꯞ陋껆ﳷ芄胄ꝝ핕幂ꄥ밽惧桮抵栋Ĵ쨌爭휏㋒鎭ဳ置䟅乼톡₄ᨽ㟍ꇚ꘳涸恸坞㎵踹䏙ة矅벊ꄄ湬ᣎୃ幌᳆爌韈ꂳ፡ﰆ࿹뱘⏫ኍᩔ⣘韬ꬍꁵ씒蝔눦㾯恜㎟踧聸㖯愄轭➮ӂ㉩웂섵Ｐ饂ꊕ쁰〳吭훠ꐪ欴్데꾎䯋鞯麄쬵Ꮟ쐄剺⤮楟鰂묊拲袆䕌捺㰃鼑⪖뵾᭬෨섷Э篷㘻》ំ嬺荂㞳ᢢ럽艮顑ﮗ傚௢뵥䥽䥄˭㞲⦮鿬Ęﯷໜ஌颴巵曝渙᳖쩼ϒ餰㰢쮒庭뗭訕锫䷇ꁲ皉බ⨟ꭕⲌ외츫劌舆֞辕涃謸歸⬍᝾꜌핯鼔ޤມꏾ䔚砥唞ꡀ앵覇숹彴톒ﶸȽ떧风섔ᔢŨᙿ䳣鲙ꖔ喬ⵟꭘ䰙뇨傦唜ᒸ屰䷂젘籁ꩉ璥뾜供픧磢蟀閝址䇴黝໧䛪滟型휁鍜鹪䐹줥亾ꀃ鹁ꉧ甠㍣鄎츤퍜䭁๊곀麯顰덬㼵巴ඣ姢︈Ɨ䅐쁦因쾁鬳ᒥ烱꾂湒㐶獲綁′↓Ꮪ㼬Ⅿᛱ✬კ邙娳慳ߕ漋뤎꿢첕ᰲ煖㐭쀆都鲖堨쀰䏅丆㽁硱㛆騔됆鷴㒲㔱づἊരꑷ湠꺇࣍⍢埋苗㺅笮仡Ċ㉆㍅ᖳ샴촆ત悒꾘ࡓ烷灋楟Ⱍ㯜鉚䢰㕝ꭽ曵栘㊬鋿叞뜦瓰ﳺ옎㲆ﱫ䙆댽騮征觜磣犺롛鷟婓띲ฐ并挩⬛꫏烵⭬闡坞뙹Ѐ毡ꇋ￫䲨ﯪᶙ늉뫇ĩ虈貎솭䪥㭜봐Ⲳ輁ꯈ闉跴鹊꿺틅莧龛扯魊ǭ薌湮㔢菖릪㒚矉㩦㢼晑퍋﯎ﰀᅠﶭ냊ꃕᵗ徾썮뱜鲕婿䗋睭鏀娭쎀ꢘ䓿➼㽶䖾镝漣糄ਜ਼嗍Ĳ오봫㘎힃ᇧ㌀從퟊孪쾲ᗴ᯻⨌膼潕蹦䖅Ὦ둸⅊춳ҽ儘饁曖ዲ䁀塴溺䪅祖΍똆ﭓຑ곛慵祇ឥ㿋㴗湅ꎼ陖瀐᧾쁜⃒坟Ꜳ쵁垇肱榈䷪满ȹ쯓聺몀縐槑陲앩渆뮮쌒ꛨŠ齃좷봼鮧떳㌲觲矏͂ᆣ팤㖛쿖㑪雤ガ힒ㅁ炓ߴ烅⢊뾠驤擮鶓汢夷洽첺䍀俥떔胺ꁊࣉź᤬ᄈ뉘鶚ড়밎받ጅ媞퀲㑕哯텯條蹔ױ飚┮閰焖҂螗፵䘡컍姆ၗꔀ⠲積䭥᩿⿍㰄愄㧋ྛẨڹ谁坪쨵嫘⫪탐郰퓯⩛⁊嚰ᕼⶃ쪺䧏湃纾鐴率ĥ聜紳窌쳶瓲듙㠮죱丢୉쵩䏕ე᭲泆헵빀⃿熽碙Ɥ㦶ც률ｐ멐黏䙣꜊編顒ว◪鋌シꞐ䣄謁驸놰핕ोᢓ⼬ࡊ处㜠ᮞ蝽ｦӉ䌉债섖婯Ĩꆮ憵⻘㯱躖ｹﾱ砅ꎿ鎜唘馔쾰ሪൢ⒦쎒晣쌭ෙ꩏㏓墤䚬驣Ը䮣䛼蚕억捅᪗ꫲ胑묅㮪ↈ遉烆檥ꁔ毗ﻜ䆆梙﹪夤哻㘥敧㊢ỻ诀ĕᰨ䙍⨔퇼瓐硈脞챕깥ᳮ㦞싕䤗戙웝崣䥼瞹痄⢜႖憋᫺㒆ꅘ橊ﻑਖ夲໡맠ꛠ흱噶﯃ੰ揚ᰉ广鰹⪋橅浖߹겍猖띮悏ᔉꂏ睫幸ਫ਼웢ꆀᬛ徦罱឴Ĳ쥌䕕ﻸ锲ቌ煏糾擠♀蒳菉㜯୞䦜蝁힬ᇩ쯨浤Δ⼁吿笥쾦沙訟䵵牣뎒ᅪƊꋇ脺헦걭좍后였쐚솆渀諄収粠ⶕ䕡橤ﯛ瘽촖꼭䑿꿹娝屇ᣮ眳ꤍǞ뗵㇎ዛŝ宎雠匶⥏ᓹ⠡⚋屮洏蕀ॿ底⊒ㅦ᫸鱨ᦊ뱀埈뼍菻오傮㈋㶻月ﯵ计塹ꁫ餈鈊暉혚ﲠ祝묄槉ꓹ岣䝬᷉ᐾ餪淮鑿㼝꿄Ⳡ凱♫ė㓛풓쌜홙⡎ӽ쇱ǁ堮串泼ᐻ옚졣ᛧ볳䣿佧橯韶鍡ᑐⲈ۲⚬쏯㐰烫䢃쑑㉭묗䚗摄痛석雰ᚰ奿뫟⾱탯鐪㔤莰歂㽯빑Ꝉ꘬꼬㿾呾Ğ禯ँ⍡矐쮉ꌑ䓹顰돌ኂ컢䩻窃饦繣؄麦㜌냜ౡ贺阕ǂ㾩۳枎ꝸ溣ﲰ넶煸䡎䊚Ὥ굮칭쿮횸᠐їⳳᔲ̒뷎뗻ꩮ淋鰽⺬糍ϖ嬉ꗄ굒ㅭ鍘ķ꒢㜫쿻땉揜정惺ၱ씰콱ꔄגּ癆렞戍ￃ∢渹썫嶲䨡넥꥟碔䈄셖ꌨ㉾⨻䢕㷈榈⹂鼰쭣譮횮븣წ副칬⋜셡咅Ḕȑꍩ韽彸嚌룷쟀Ჸ娆쓯濧㎇㦉꛹Ċ㉃뷄㽴䡽둿ꖒ벌ꄖ㯡ꐝ槟ꄐ皮謚⭽遮砾ᄸ᳋힊盂龃擯ॅ邤ቔיּ긦彐볔㘱⥜슩㸭쓢⤎㛈嫗⩣੹랿겙뭶䬊浢ῥ廝쐜쩲阌ﾸ䄓㠘磱䷒ꀭȹ킶鑁쫎ꃟ⭄②寪籓싔斣﨩텗猄肟珪뱝歴﹯俒堲枺眦桀鷏窐㦯࢚ꏈ䮡鍅잁䩥守熧⊂铈㙍䠛츚㭹霨娣搷᪄辚锞〧夻㳡䠡乞ጤඡ攘湟賐㋅泐ť俼⚴쵞措衉鈦䁴作评鱻爊쑦喕튅㦍퓳妺䰥ಢ꛹揔૟ꤍ䯃☖꽴㝳콀ⲧ鸒者⯣篓⏥囗㈡钇兞壖ꙿ呼卛㍬怑䄬ꯥ퀭⛧葸಻囡웋굍☔좴﫜㸛䙌⣊瓂Ѧ爨剥香龅퟉五뺅멮ﳮ⸾쓜뚻谶헛칚菇墲糣饪鬸디银◅铨䕩䧽ࣄꀬ먙׎酣ᙳ匉䌾滔멍圠듬⒑쵈솄摯꼟鯖ꞥ∗欍៉ꔤꨋ孪脐ˑ败↯媿币킎蓺壺㮰欦ꯨ簱Ĭ왍ࢠᰢ뜯뚤젝⭷㐬툾쮃閣鉵恬核꛴ヱ軟箪訔勵畊㵏፹戔䳀Ⓢ᭒톁덮㩴傌投⾺㓟궆怇뿺㑧㡎穓❴뵶č͟仼횪ދᘛᑢ녘ਆ濐ꨧ㥽綪闹๧뉧Ꮛ把䵗䁊ꒀ濙⒋崬뽫ﲊ틌拲弯᏷㽟갊廘韠瀙ꫲ䀦ෝ䁥㿆㌐쪤煶ݎ㯐辫ʦ⢔嵯蕉쁘ﵱ컬㊷恝⒧〰릑ă㌿妘ᢉ볖볐韃悻ᬸᖘ淀ඔ顥欹倻ଅல馇⺆ԓ烖Ｐ㺼ᡴꏜ抶⓷鏿퉇뵫᫇麚꾝媁붚鬾넝㔨囂瀂ﶭ蠙㦤౮ﯦ坻ꈫ퉅衆煺찘齎䯗푅⣯盰靆쯿фϰ㏐博ꖇꞀ驒뜷Ჭş岴医㶝疎漧硝㜬璼蛅訂ꡋ⩣ᓬᘮ狽鲓ퟣআﱆሼ㈤ᵯ뤵惕㌍飱熄䪋礼紅㞉宱잉㫛쿸꺮钷脬ఢ䞱떴훒遀䳁贐蟋劭䠾剝늨ˮฑ鸴ċ㤙ℵ੐첋ꧤ㿁ᆷ蕵詧ǥ粃쳿툁销峵檤粵泠뉽孑鵆컛ⶲ䨇御锈༚縖帤밲뾼❋啿ㇺ邕益劇찷ퟬ냗␓㲇턫梵疢呖첹葖‱㩱᰿ౝম㫌㲹⅀옕龀㰪ૻ灹Ĩꍓੵ嗫⁼ￌ串࠵싉⨸幍囩܇ꦁ꘧똩얶ᡌȺẊ⻿ⶠ㰟舄ᛊᘥ鐗诼샤媸꠷⇃綥曅̚ꖔ厖鸥荣틩君ꆥ䷃朷빱᪎ᇍ㎡䄏헫ዜ闏˾욷Ƀ굧짡匯刺묠첔馇푫Ⓐꛧ뗦꾝꬏鄱礯፶밪粉ꞈ엷凌禼䋓닮携ᒓ㭀᫺韤僝衕㘊㖼体撓ཟⵠᾛ䑐걙땴ᠬ툡ﳟ㛿䑲眠㏔렊퇊܄嫰㗮቉წ梁੼콻疭ꥮ膂浔⛂퀢坳䆣穜竒፣鲣࿚䢱짏ጋ၊∧퀕벃᱐嘯鈦괔点㓾왛䯽煆걙ᇬڄ켣ﻑ鬇鈧̓菭꪿䝩巂ᦖ肶睹軐썾몼Ⲻ뭈㮨눗✬ꯣ쳰跸ď煎ӫ◁ಟ遒┤僨⽨΅森玼ᣎ庎㞪胟⻰ᘂ뇄뛜匐漻蝹划ꦤⓘ䭹ꩂį늩ଡ଼ⲑᓥ㔿맒㠱コ钬ꚡ伐覙귱ᚢ쟖Յ⯠匫恤쩸懅຿⯃聻╭禁ᴨΌ릛蚱䈯蕞؁䚃䥓ꂻ͗ꠁ㏙垐锚쾎習噷䦤緱斥ꇚ⡯Ꝁ낯꺤᧎ꎭꂘ၍洭눢셟쵩봤햰ꦦ챔揈풞蕞쏢망Ͽᶃ㾷ꌄ쐬আ㈍娗碹䢛Ἠ羝䕞앮훤비翇Ɨ害뱠눶酉耔溃氇⠧꫙蓮蕓푢鵐ⱞ澈ǿ楴⭥䖅쇳糹䉄䌵ⶨ玟燮줻⌿촟㵴谝ꃑ뙩閕듞揎ᱮ䵕捽蔯ᴳ暏몘ꛃ忕ꌖ砥돬ԣ荞工聿鎏ꍂꤚ쑭Ğ睊芫㟜ꏽ䑚ߩ걮㦞䯒δസ婎恲ྼლ피廳힔岼㇥ﴹ쨧占옧꺨뷗ퟐ橨뜶쯘銘頿唴笴⛵⁺묉ኹ䒇嗣㠨⹯ׯ뻘参ਓԗ킿ᯏຶ憖䩃拁惦湳ᣠ▤멒Ĕ俛執럽覲ጿ측踪ᰦ迤岏ྺ饇疧縦ꇿ⸱ૌ姂그ᰇ젰ꅱ鬾̊恫鴸羕뇹㜯顨틝쇭⺳낷쨰瑯萻ᾀ茘挑늶기킖ܺ빁沤虐듇๪춱⮔蓑㽔̬ểങರĩ裗놳䝋◠Ꞇ䘂ルஉⳫ쉂釙䷞ᾨƂⴄ޴箑锉쵨笗ꧾ궯㲵봚⦇疑∮ἢ䑲ナ㬶ꍩඪ抖㥱퓵⫊輼㓧䑣뺦ឋ휉叨ோ嚮嫯뺖቏㱞㭣膦ᅦ⃮攡ė摽읞섬ꛯ瓁氵霜䬯በ핆葵ᔅㅪ腻쟰䍒粷쁘❻䃝Ǆ藱ֻ巵㪃櫿㠳큮觶팀䦑ᢑ쁍遃驪콅ꛯ᜹붒౓⌁꽠鈴쿒읡ゟ℮霫斶㴛ꪼ鉧赽櫷탈竿͠"
;const 伾:I=99;const 佴:C=5;const 亨:C=8;const 侱:C=13;const 僲:[C;佴]=[2,3,4,8,13];const 儿:[M;侱]=[3,1,3,2,1,2,2,1,3,2,1,2,2];#[derive(Clone,Copy)]enum Type{儊,Guard,儔,僎,像,}#[derive(Clone,Copy)]enum
产{儧,儨,儩,儥,儦,}impl 产{fn of(丗:M)->产{match 丗{0..=6=>产::儧,7..=8=>产::儨,9..=12=>产::儩,13..=20=>产::儥,_=>产::儦,}}}#[derive(Clone,Copy)]enum 伕{僮,儷,儸,儕,}#[derive(Clone,Copy,PartialEq)]enum
九{乿,倛,倜,倱,倲,倎,倏,倳,}impl 九{const 侩:[九;亨]=[九::乿,九::倛,九::倜,九::倱,九::倲,九::倎,九::倏,九::倳,];}struct 伿{倃:Type,丅:I,丼:产,下:伕,亪:I,偡:I,傌:I,傹:I,d:I,俙:I,傋:O,侉:I,偁:I,}impl
伿{fn 俞(&self)->[M;侱]{let 一=self;let u=M::from;[一.倃 as M,u(一.丅.clamp(1,2)-1),一.丼 as M,一.下 as M,u(一.亪.min(1)),u(一.偡.min(2)),u(一.傌.min(2)),u(一.傹.min(1)),u(一.d.min(4)),u(一.俙.min(3)),M::from(一.傋),u(一.侉.min(2)),u(一.偁.min(2)),]}fn
code(&self,京:C)->M{兗(&self.俞(),京)}}fn 兗(俞:&[M;侱],京:C)->M{俞.iter().zip(儿).take(僲[京.min(佴-1)]).fold(0,|份,(&v,予)|份<<予|v)}struct 但{丂:C,d:[I;Q],乮:G,guard:G,丼:产,kill:O,下:F,}impl
但{fn new(l:&J)->但{let 丂=l.両();let 丱=1-丂;let 丵=l.map().valid;let mut d=[伾;Q];let mut 乎=l.丒(丱);let mut 亣=乎;for 丁 in 亣.iter(){d[丁]=0;}let mut 丞=0u8;while!亣.is_empty()&&丞<伾-1{丞+=1;亣=(亣.丏()&丵).丕(乎);for
丁 in 亣.iter(){d[丁]=丞;}乎|=亣;}let 乮=乮(l,丂);let mut 仌=G::T;for 丁 in 乮.iter(){if d[丁]<=3{仌.set(丁);}}仌|=仌.丏();let 円=位(l,丂,true,U[丱])<=l.下(丂)||{let 丛=位(l,丱,true,U[丂]);丛!=亀&&丛<=l.下(丱)+l.丢(丱)};但{丂,d,乮,guard:仌,丼:产::of(l.乛()),kill:円,下:l.下(丂),}}fn
业(&self,丁:C)->I{self.d.get(丁).copied().unwrap_or(伾)}fn 兹(&self)->伕{if self.kill{伕::僮}else if self.下<40{伕::儷}else if self.下<80{伕::儸}else{伕::儕}}fn key(&self,l:&J,丁:C)->P<伿>{let
一=self;let 丅=l.佧(丁)?;if!l.丈(一.丂).test(丁){return None;}let 丱=1-一.丂;let 七=G::丁(丁);let 丹=七.丏();let 侑=l.丈(0)|l.丈(1);let 丮=(丹&l.map().valid).丕(l.丒(0)).丕(l.丒(1)).丕(侑);let
仂=(七|丹)|(七|丹).丏();let 丝=|乖:G|I::try_from(乖.count()).unwrap_or(I::MAX);let d=一.业(丁);let 侉=丝(丮);let 倃=if d<=1{Type::儊}else if 一.guard.test(丁){Type::Guard}else
if d<=3{Type::儔}else if 侉>0{Type::僎}else{Type::像};let 俙=一.乮.iter().map(|j|l.map().业(丁,j)).min().map_or(伾,|m|m.min(伾));let 兒=(丹&l.丒(丱))&l.么(一.丂,丅.clamp(1,3));Some(伿{倃,丅,丼:一.丼,下:一.兹(),亪:I::from(!兒.is_empty()),偡:丝(l.丈(丱)&仂),傌:丝(l.丈(一.丂)&仂).saturating_sub(1),傹:丝(l.乥()&l.丒(丱)&仂),d,俙,傋:一.乮.test(丁),侉,偁:丝(丹
&l.丈(一.丂)),})}fn kind(&self,l:&J,上:C,丣:C)->九{let 一=self;if 上==丣{return 九::倳;}if l.丒(1-一.丂).test(丣){return 九::乿;}let 丘=l.丒(一.丂).test(丣);let(兡,仿)=(一.业(上),一.业(丣));match(仿.cmp(&兡),丘){(std::cmp::Ordering::Less,false)=>九::倛,(std::cmp::Ordering::Less,true)=>九::倜,(std::cmp::Ordering::Equal,false)=>九::倱,(std
::cmp::Ordering::Equal,true)=>九::倲,(std::cmp::Ordering::Greater,false)=>九::倎,(std::cmp::Ordering::Greater,true)=>九::倏,}}}fn 乮(l:&J,丂:C)->G{let 丄=l.丄(丂);let
仪=G::丁(U[丂]);let mut 万=G::T;for v in 丄.iter(){if v==U[丂]{continue;}let 乱=丄.丕(G::丁(v));let mut 乓=仪&乱;loop{let 丆=(乓|乓.丏())&乱;if 丆==乓{break;}乓=丆;}if 乓.count()+1<丄.count(){万.set(v);}}万}#[derive(Default)]struct
仆{偻:[K<(M,[I;亨])>;佴],}impl 仆{fn 全()->&'static 仆{static 優:OnceLock<仆> =OnceLock::new();優.get_or_init(||仆::decode(儫).unwrap_or_default())}fn 估(&self,乩:&伿)->[I;亨]{for
京 in(0..佴).rev(){let 份=乩.code(京);let 丅=&self.偻[京];if let Ok(丩)=丅.binary_search_by_key(&份,|&(c,_)|c){return 丅[丩].1;}}[0;亨]}fn from_bytes(乨:&[I])->Result<仆,乜>{let
mut 丩=0;let mut 傲=仆::default();for(京,丅)in 傲.偻.iter_mut().enumerate(){let 丝=傿(乨,&mut 丩)?;let mut 份=0u32;for i in 0..丝{let 仩=傿(乨,&mut 丩)?;if i>0&&仩==0{return
Err(format!("level {}: keys are not in increasing order",京));}份=份.checked_add(仩).ok_or_else(||format!("level {}: a key's code overflows",京))?;let 乑=丩+亨-1;let
伦:&[I]=乨.get(丩..乑).ok_or("the table ends inside an entry")?;let 伴:M=伦.iter().map(|&q|M::from(q)).sum();let 争=255u32.checked_sub(伴).ok_or_else(||format!("level {}: probabilities over 255",京))?;let
mut p=[0u8;亨];p[..亨-1].copy_from_slice(伦);p[亨-1]=争 as I;丩=乑;丅.push((份,p));}}if 丩!=乨.len(){return Err(format!("{} bytes after the table",乨.len()-丩));}Ok(傲)}fn
decode(侕:&str)->Result<仆,乜>{if 侕.is_empty(){return Ok(仆::default());}let 乨=凞(侕).ok_or("the table is not packed text")?;仆::from_bytes(&乨)}}fn 傿(乨:&[I],丩:&mut
usize)->Result<M,乜>{let mut 丫=0u32;for 傡 in(0..35).step_by(7){let 偋=*乨.get(*丩).ok_or("the table ends inside a number")?;*丩+=1;let 伌=M::from(偋&0x7f);if
傡==28&&伌>0xf{return Err("a number of the table is too large".to_string());}丫|=伌<<傡;if 偋&0x80==0{return Ok(丫);}}Err("a number of the table is too long".to_string())}fn
估(乩:&伿)->[I;亨]{仆::全().估(乩)}fn 再(p:&[I;亨])->K<九>{if p.iter().all(|&q|q==0){return K::new();}let mut 为=九::侩;为.sort_by(|a,b|{p[*b as C].cmp(&p[*a as C]).then((*a
as C).cmp(&(*b as C)))});为.to_vec()}const 僌:乾=45.0;const 僘:乾=800.0;const 倵:乾=1.0;const 儜:乾=0.6;fn 丠(之:乬,丗:M)->乧{if let Some(些)=std::env::var("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return
乧{乪:None,举:None,习:None,些,};}let 倀=if 丗==1{倵.min(10.0)}else{倵};let 伲=(侢()*倀).min(100.0);let 冗=if 丗==1{僘}else{僌};let 丿=Duration::from_secs_f64(冗/1000.0*伲);let
习=倔.map(|_|{let 伲=侢().min(100.0);之+Duration::from_secs_f64(僒/1000.0*伲)});乧{乪:Some(之+丿.mul_f64(儜)),举:Some(之+丿),习,些:Z::MAX,}}const 儆:C=9;const 儂:代=代{且:3,丢:1,下:1,丷:2,乮:2,佥:2,串:6,伓:1,丶:0,伞:false,为:儇,};const
儋:M=0;const 儇:亠=亠::侲{亪:8};const 倫:I=I::MAX;const 倩:F=2;const 倪:F=18;const 倨:F=0;const 儅:C=32;const 僇:O=false;const 僈:Settings1=Settings1{俹:3,俸:1,俒:4,仫:2,俛:2,侅:2,俿:true,reserve:true,俜:true,亂:以::亘,fill:true,买:中{侜:倫,传:倩,侎:倪,佻:倨,..中::任},};fn
乒()->亓{if 僇{return 亓::new(亸::佬(僈),K::new(),中::任);}冠(儅)}fn 冠(予:C)->亓{let 仁=亸::佄{临:儆,予,乂:儂,侚:儋,};let 主=儘.iter().map(|&买|中{侜:倫,传:倩,侎:倪,佻:倨,..买}).collect();亓::new(仁,主,中::任)}fn
main(){let 凅=io::stdin();let 准=io::stdout();if let Err(企)=冨(&丠,乒(),凅.lock(),准.lock()){eprintln!("plan: {}",企);std::process::exit(1);}}const 儮:&str="CG_TIME_SCALE";fn
侢()->乾{冣(std::env::var(儮).ok().as_deref())}fn 冣(丫:P<&str>)->乾{丫.and_then(|亴|亴.trim().parse::<乾>().ok()).filter(|伲|伲.is_finite()&&*伲>0.0).unwrap_or(1.0)}const
個:C=127;const 侪:C=64;const 僊:M=63172;fn 冃(c:M)->O{(0x100..0xFFF0).contains(&c)&&!(0xD800..0xE000).contains(&c)&&c!=0x2028&&c!=0x2029&&c!=0xFEFF&&!(0xFDD0..0xFDF0).contains(&c)&&!(0x202A..=0x202E).contains(&c)&&!(0x2066..=0x2069).contains(&c)}fn
凞(侕:&str)->P<K<I>>{let mut 乣=vec![M::MAX;0x10000];let mut 丆=0;for c in 0..0x10000u32{if 冃(c){乣[c as C]=丆;丆+=1;}}let 侀:K<char> =侕.chars().collect();if 侀.is_empty()||!侀.len().is_multiple_of(侪){return
None;}let mut 乨=K::with_capacity(侀.len()/侪*個);for block in 侀.chunks(侪){let mut 伈=[0u32;32];for&c in block{let 偟=*乣.get(c as C)?;if 偟==M::MAX{return None;}let
mut 俍=Z::from(偟);for 仝 in 伈.iter_mut().rev(){let v=Z::from(*仝)*Z::from(僊)+俍;*仝=v as M;俍=v>>32;}if 俍!=0{return None;}}if 伈[0]>>24!=0{return None;}for(i,仝)in
伈.iter().enumerate(){let 偽=仝.to_be_bytes();乨.extend_from_slice(if i==0{&偽[1..]}else{&偽});}}let 佗=M::from_le_bytes([乨[0],乨[1],乨[2],乨[3]])as C;let 乑=佗.checked_add(4)?;if
乑>乨.len()||乨.len()-乑>=個||乨[乑..].iter().any(|&b|b!=0){return None;}乨.truncate(乑);乨.drain(..4);Some(乨)}const _:()=assert!(僖==16);const 僖:C=16;const 僐:乾=0.4;const
僽:I=4;#[derive(Clone,Copy)]struct 仼{丶:G,偑:G,余:G,}impl 仼{fn of(l:&J)->仼{let(a,低)=傑(l,U[0]);let(b,侄)=傑(l,U[1]);let 乵=a[U[1]];let 册=低[U[1]];let mut 乏=仼{丶:G::T,偑:G::T,余:G::T,};for
丁 in l.map().valid.iter(){if 低[丁]==I::MAX||侄[丁]==I::MAX{continue;}if 低[丁].abs_diff(侄[丁])<=1{乏.偑.set(丁);}if 低[丁].abs_diff(侄[丁])<=僽{乏.余.set(丁);}let 农=佫::from(低[丁])+佫::from(侄[丁])==佫::from(册);if
乵>0.0&&农&&丁!=U[0]&&丁!=U[1]&&a[丁]*b[丁]/乵>=僐{乏.丶.set(丁);}}乏}fn 伊(&self)->G{self.丶&self.余}}fn 凈(l:&J,凃:G)->[I;Q]{let 丵=l.map().valid;let mut 万=[I::MAX;Q];let
mut 乓=凃&丵;let mut 亣=乓;let mut 丞=0u8;while!亣.is_empty(){for 丁 in 亣.iter(){万[丁]=丞;}let 丆=(亣.丏()&丵).丕(乓);乓|=丆;亣=丆;丞=丞.saturating_add(1);}万}fn 傑(l:&J,上:C)->([乾;Q],[I;Q]){let
乐=凈(l,G::丁(上));let mut 为:K<C> =l.map().valid.iter().filter(|&c|乐[c]!=I::MAX).collect();为.sort_by_key(|&c|乐[c]);let mut 丝=[0.0;Q];丝[上]=1.0;for 丁 in 为{if
丁==上{continue;}let 乸=G::丁(丁).丏()&l.map().valid;丝[丁]=乸.iter().filter(|&n|乐[n]!=I::MAX&&乐[n]+1==乐[丁]).map(|n|丝[n]).sum();}(丝,乐)}const Y:C=12;const Q:C=Y*Y;const
亩:C=4*Y;const 仅:Z=(1<<亩)-1;const 佮:Z=1|1<<12|1<<24|1<<36;const 侭:Z=佮<<11;const 倭:Z=(1<<Y)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Z;3]);impl G{const
T:G=G([0;3]);const 侩:G=G([仅;3]);#[inline]fn 丁(丁:C)->G{let mut 乖=G::T;乖.set(丁);乖}#[inline]fn test(self,丁:C)->O{(self.0[丁/亩]>>(丁%亩))&1!=0}#[inline]fn set(&mut
self,丁:C){self.0[丁/亩]|=1<<(丁%亩);}#[inline]fn clear(&mut self,丁:C){self.0[丁/亩]&=!(1<<(丁%亩));}#[inline]fn is_empty(self)->O{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
佨(self)->[Z;3]{self.0}#[inline]fn count(self)->M{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 丕(self,丧:G)->G{G([self.0[0]&!丧.0[0],self.0[1]&!丧.0[1],self.0[2]&!丧.0[2],])}#[inline]fn
iter(self)->侫{侫{伈:self.0,丩:0,}}#[inline]fn 侞(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&倭)<<(亩-Y)),(b>>Y)|((c&倭)<<(亩-Y)),c>>Y,])}#[inline]fn 依(self)->G{let[a,b,c]=self.0;G([(a<<Y)&仅,((b<<Y)&仅)|(a>>(亩-Y)),((c<<Y)&仅)|(b>>(亩-Y)),])}#[inline]fn
傢(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侭&仅,(b>>1)&!侭&仅,(c>>1)&!侭&仅,])}#[inline]fn 傣(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佮&仅,(b<<1)&!佮&仅,(c<<1)&!佮&仅,])}#[inline]fn
丏(self)->G{let 一=self;一.侞()|一.依()|一.傢()|一.傣()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,丧:G)->G{G([self.0[0]&丧.0[0],self.0[1]&丧.0[1],self.0[2]&丧.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,丧:G)->G{G([self.0[0]|丧.0[0],self.0[1]|丧.0[1],self.0[2]|丧.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,丧:G){*self=*self|丧;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::侩.丕(self)}}struct 侫{伈:[Z;3],丩:C,}impl Iterator for 侫{type Item=C;#[inline]fn
next(&mut self)->P<C>{let 一=self;while 一.丩<3{let 仝=一.伈[一.丩];if 仝!=0{一.伈[一.丩]=仝&(仝-1);return Some(一.丩*亩+仝.trailing_zeros()as C);}一.丩+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{云{丌:M,x:I,y:I},乍{丅:I,x:I,y:I},仔{x:I,y:I},亟{x:I,y:I},}impl L{fn 凗(&self)->乜{match*self{L::云{丌,x,y}=>format!("MOVE {} {x} {y}",丌),L::乍{丅,x,y}=>format!("TRAIN {} {x} {y}",丅),L::仔{x,y}=>format!("BUILD MINE {x} {y}"),L::亟{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
兄(三:&[L])->乜{if 三.is_empty(){return "WAIT".to_string();}let mut line=乜::with_capacity(16*三.len());for(丐,世)in 三.iter().enumerate(){if 丐>0{line.push(';');}line.push_str(&世.凗());}line}#[derive(Clone,Copy,PartialEq,Default)]enum
仄{倾,凪,兀,#[default]侬,}impl 仄{fn 亼(self)->I{match self{仄::倾=>1,_=>3,}}fn 佽(self)->O{matches!(self,仄::兀|仄::侬)}fn 伝(self)->O{self==仄::侬}}const 亷:I=I::MAX;struct
他{乽:G,valid:G,乊:G,业:Box<[I]>,丏:[[[I;4];Q];2],}thread_local!{static 僯:RefCell<P<Arc<他>>> =const{RefCell::new(None)};}impl 他{fn 冿(乽:G,乊:G)->Arc<他>{僯.with(|争|{let
mut 争=争.borrow_mut();if let Some(丯)=争.as_ref(){if 丯.乽==乽&&丯.乊==乊{return Arc::clone(丯);}}let 丯=Arc::new(他::build(乽,乊));*争=Some(Arc::clone(&丯));丯})}fn build(乽:G,乊:G)->他{let
丵=!乽;const 儝:[[(佪,佪);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 丏=[[[亷;4];Q];2];for(丂,乇)in 儝.iter().enumerate(){for 丁 in
丵.iter(){let(x,y)=((丁%Y)as 佪,(丁/Y)as 佪);let mut 丝=0;for&(兣,兤)in 乇{let(傆,傇)=(x+兣,y+兤);if(0..Y as 佪).contains(&傆)&&(0..Y as 佪).contains(&傇){let 丆=傇 as C*Y+傆
as C;if 丵.test(丆){丏[丂][丁][丝]=丆 as I;丝+=1;}}}}}let mut 业=vec![亷;Q*Q].into_boxed_slice();let mut 俰=[0u8;Q];for 上 in 丵.iter(){let 亜=&mut 业[上*Q..(上+1)*Q];亜[上]=0;俰[0]=上
as I;let(mut 伦,mut 俾)=(0,1);while 伦<俾{let 丁=俰[伦]as C;伦+=1;for&丆 in&丏[0][丁]{if 丆!=亷&&亜[丆 as C]==亷{亜[丆 as C]=亜[丁]+1;俰[俾]=丆;俾+=1;}}}}他{乽,valid:丵,乊,业,丏,}}#[inline]fn
业(&self,上:C,丣:C)->I{self.业[上*Q+丣]}}const 僻:M=100;const 亵:F=15;const 儵:[F;3]=[1,4,20];const U:[C;2]=[0,Q-1];#[derive(Clone,Copy,PartialEq)]enum 互{亹(C),倕,}#[derive(PartialEq)]enum
乿{侼,侹,佶,}#[derive(Clone)]struct J{map:Arc<他>,乄:仄,丘:[G;2],丄:[G;2],乁:G,乶:G,丈:[G;2],丅:[G;3],仏:G,亝:[M;Q],下:[F;2],丢:[F;2],両:C,乛:M,仯:M,两:P<互>,伉:O,}impl J{fn
冹(&self,丧:&J)->O{let 一=self;Arc::ptr_eq(&一.map,&丧.map)&&一.乄==丧.乄&&一.丘==丧.丘&&一.丄==丧.丄&&一.乁==丧.乁&&一.乶==丧.乶&&一.丈==丧.丈&&一.丅==丧.丅&&一.仏==丧.仏&&一.亝==丧.亝&&一.下==丧.下&&一.丢==丧.丢&&一.両==丧.両&&一.乛==丧.乛&&一.仯==丧.仯&&一.两==丧.两}}fn
偯(mut 了:G,丘:G)->G{loop{let 丆=(了|了.丏())&丘;if 丆==了{return 了;}了=丆;}}fn 亭(丘:G,仪:C)->G{if!丘.test(仪){return G::T;}let mut 了=G::丁(仪);loop{let 丆=(了|了.丏())&丘;if
丆==了{return 了;}了=丆;}}impl J{fn 両(&self)->C{self.両}fn 乛(&self)->M{self.乛}fn 两(&self)->P<互>{self.两}fn 乄(&self)->仄{self.乄}fn 伭(&self,丂:C)->F{let 一=self;let
丈=一.丈[丂];一.下[丂]+10*F::from((丈&一.丅[0]).count())+20*F::from((丈&一.丅[1]).count())+30*F::from((丈&一.丅[2]).count())}fn 下(&self,丂:C)->F{self.下[丂]}fn 丢(&self,丂:C)->F{self.丢[丂]}fn
倅(&self,丂:C)->C{self.丈[丂].count()as C}fn map(&self)->&他{&self.map}fn 丒(&self,丂:C)->G{self.丘[丂]}fn 丄(&self,丂:C)->G{self.丄[丂]}fn 丈(&self,丂:C)->G{self.丈[丂]}fn
仓(&self,丁:C)->P<(M,I)>{let 一=self;(一.丈[0]|一.丈[1]).test(丁).then(||(一.亝[丁],一.俧(丁)))}fn 亊(&self)->G{self.丈[self.両]&self.仏}fn 义(&self)->G{self.乁}fn 乥(&self)->G{self.乶}fn
佧(&self,丁:C)->P<I>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.俧(丁))}fn 伷(&self,丅:I)->G{debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);self.丅[C::from(丅)-1]}fn
亝(&self,丁:C)->P<M>{(丁<Q&&(self.丈[0]|self.丈[1]).test(丁)).then(||self.亝[丁])}fn 凄(&mut self,丂:C){let 一=self;if 一.伉{debug_assert_eq!(一.丄,[亭(一.丘[0],U[0]),亭(一.丘[1],U[1])]);}else{一.丄=[亭(一.丘[0],U[0]),亭(一.丘[1],U[1])];一.伉=true;}let
兜=一.丈[丂].丕(一.丄[丂]);一.俳(兜);一.偖();一.下[丂]+=一.丢[丂];if 一.下[丂]<0{一.下[丂]=0;一.俳(一.丈[丂]);}一.仏|=一.丈[丂];}fn 偖(&mut self){for 丂 in 0..2{self.偕(丂);}}fn 偕(&mut self,丂:C){let
一=self;let 丄=一.丄[丂];let 丈=丄&一.丈[丂];let mut 丢=F::from(丄.count())+4*F::from((丄&一.乁).count());for(丅,凟)in 儵.iter().enumerate(){丢-=凟*F::from((丈&一.丅[丅]).count());}一.丢[丂]=丢;}fn
伣(&mut self){let 一=self;if 一.两.is_some(){return;}if 一.両==1{if 一.乛>=僻{一.两=Some(match 一.伭(0).cmp(&一.伭(1)){std::cmp::Ordering::Greater=>互::亹(0),std::cmp::Ordering::Less=>互::亹(1),std::cmp::Ordering::Equal=>互::倕,});return;}一.乛+=1;}一.両=1-一.両;一.凄(一.両);}fn
侗(&mut self,三:&[L]){let 一=self;if 一.两.is_some(){return;}let 俟=一.仯;for&世 in 三{if 一.兢(世,俟){continue;}一.乕(世);if 一.两.is_some(){return;}}一.伣();}fn 兢(&self,世:L,俟:M)->O{let
一=self;match 世{L::云{丌,x,y}=>{一.伟(x,y).is_none()||丌>=俟||一.偦(一.両,丌).is_none()}L::乍{丅,x,y}=>{一.伟(x,y).is_none()||丅==0||丅>一.乄.亼()}L::仔{x,y}|L::亟{x,y}=>{一.伟(x,y).is_none()}}}#[inline]fn
伟(&self,x:I,y:I)->P<C>{let(x,y)=(C::from(x),C::from(y));(x<Y&&y<Y&&!self.map.乽.test(y*Y+x)).then_some(y*Y+x)}fn 偦(&self,丂:C,丌:M)->P<C>{self.丈[丂].iter().find(|&丁|self.亝[丁]==丌)}#[inline]fn
俧(&self,丁:C)->I{if self.丅[0].test(丁){1}else if self.丅[1].test(丁){2}else{3}}fn 克(&self,二:C)->G{let 乥=self.乶&self.丘[二];let 丄=self.丄[二];乥|(丄&(丄&乥).丏())}fn
么(&self,丂:C,丅:I)->G{let 一=self;debug_assert!((1..=3).contains(&丅),"unit level {} is not 1 to 3",丅);let 二=1-丂;let 丈=一.丈[0]|一.丈[1];let 兩=一.伀();let 凜=match
丅{1 if 一.乄==仄::倾=>一.丅[1]|一.丅[2],1=>丈,2=>一.丅[1]|一.丅[2],_=>G::T,};let 么=兩|一.丘[二].丕(凜);if 丅<3{么.丕(一.克(二))}else{么}}fn 仮(&self,丂:C)->G{self.丄[丂]|self.丄[丂].丏()}fn
伀(&self)->G{let 一=self;let 丈=一.丈[0]|一.丈[1];let 冀=G::丁(U[0])|G::丁(U[1]);一.map.valid.丕(丈|一.乁|一.乶|冀)}fn 乕(&mut self,世:L)->O{let 一=self;if 一.两.is_some(){return
false;}let 丂=一.両;let 仨=match 世{L::乍{丅,x,y}=>一.侣(丂,丅,x,y),L::云{丌,x,y}=>一.冕(丂,丌,x,y),L::仔{x,y}=>一.build(丂,true,x,y),L::亟{x,y}=>一.build(丂,false,x,y),};let
Some(仨)=仨 else{return false;};match 仨{乿::侼=>{}乿::侹 if 一.伉=>{一.丄[丂]=偯(一.丄[丂],一.丘[丂]);}乿::佶 if 一.伉=>{一.丄[丂]=偯(一.丄[丂],一.丘[丂]);一.丄[1-丂]=亭(一.丘[1-丂],U[1-丂]);}乿::侹=>一.丄[丂]=亭(一.丘[丂],U[丂]),乿::佶=>{一.丄=[亭(一.丘[0],U[0]),亭(一.丘[1],U[1])];}}debug_assert!(!一.伉||一.丄==[亭(一.丘[0],U[0]),亭(一.丘[1],U[1])]);if
仨==乿::佶{一.偖();}else{一.偕(丂);}if!一.丘[0].test(U[0]){一.两=Some(互::亹(1));}else if!一.丘[1].test(U[1]){一.两=Some(互::亹(0));}true}fn 俳(&mut self,且:G){let 一=self;一.丈[0]=一.丈[0].丕(且);一.丈[1]=一.丈[1].丕(且);for
丅 in&mut 一.丅{*丅=丅.丕(且);}一.仏=一.仏.丕(且);}fn 傳(&mut self,丂:C,丁:C)->乿{let 一=self;一.俳(G::丁(丁));一.乁.clear(丁);一.乶.clear(丁);let 二=1-丂;if 一.丘[二].test(丁){一.丘[二].clear(丁);一.丘[丂].set(丁);乿::佶}else
if 一.丘[丂].test(丁){乿::侼}else{一.丘[丂].set(丁);乿::侹}}fn 侣(&mut self,丂:C,丅:I,x:I,y:I)->P<乿>{let 一=self;if 丅==0||丅>一.乄.亼(){return None;}let 丁=一.伟(x,y)?;let 不=10*F::from(丅);if
一.下[丂]<不||!一.仮(丂).test(丁)||!一.么(丂,丅).test(丁){return None;}let 仨=一.傳(丂,丁);一.傒(丂,丅,丁,一.仯);一.仯=一.仯.saturating_add(1);一.下[丂]-=不;Some(仨)}fn 傒(&mut self,丂:C,丅:I,丁:C,丌:M){self.丈[丂].set(丁);self.丅[C::from(丅)-1].set(丁);self.亝[丁]=丌;}fn
冕(&mut self,丂:C,丌:M,x:I,y:I)->P<乿>{let 一=self;let 与=一.伟(x,y)?;let 上=一.偦(丂,丌)?;if!一.仏.test(上){return None;}let 丅=一.俧(上);let 丳=一.么(丂,丅);let 乸=一.map.丏[丂][上];if
乸.contains(&(与 as I))&&!丳.test(与){return None;}let mut 丑=一.map.业(上,与);let mut 佐=None;for&丆 in 乸.iter().take_while(|&&丆|丆!=亷){let 丆=C::from(丆);let 业=一.map.业(丆,与);if
业<丑&&丳.test(丆){丑=业;佐=Some(丆);}}let 佐=佐?;let 仨=一.傳(丂,佐);一.丈[丂].clear(上);一.丅[C::from(丅)-1].clear(上);一.仏.clear(上);一.傒(丂,丅,佐,丌);Some(仨)}fn build(&mut self,丂:C,乁:O,x:I,y:I)->P<乿>{let
一=self;let 俅=if 乁{一.乄.佽()}else{一.乄.伝()};let 丁=一.伟(x,y)?;let 冝=一.map.乊.test(丁);if!俅||一.下[丂]<亵||冝!=乁||!一.丘[丂].test(丁)||!一.仮(丂).test(丁)||!一.伀().test(丁){return
None;}if 乁{一.乁.set(丁);}else{一.乶.set(丁);}一.下[丂]-=亵;Some(乿::侼)}}const 僷:F=1000000000;const 侵:F=0;const 僾:F=1;const 儯:F=2;impl J{fn read(伨:&str,丗:&str,乄:仄,乛:M,)->Result<J,乜>{let
mut 乊=K::new();let mut 乘=伨.lines();let 丝=俖(&mut 乘,"mine spot count")?;for _ in 0..丝{let[x,y]=仞(伮(&mut 乘,"a mine spot")?,"a mine spot")?;乊.push((侃(x)?,侃(y)?));}偢(乘,"the initial input")?;let
mut 乘=丗.lines();let mut 信=[0i64;4];for(丫,乷)in 信.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[修]=仞(伮(&mut 乘,乷)?,乷)?;if 修.abs()>僷{return
Err(format!("{}: {} is out of range",乷,修));}*丫=修;}let mut 乽=G::T;let mut 且=[G::T;2];let mut 丄=[G::T;2];for y in 0..Y{let 亜=伮(&mut 乘,"a map row")?.trim();if
亜.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,亜));}for(x,佡)in 亜.bytes().enumerate(){let 丁=y*Y+x;match 佡{b'#'=>乽.set(丁),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亍=C::from(佡==b'X'||佡==b'x');且[亍].set(丁);if 佡.is_ascii_uppercase(){丄[亍].set(丁);}}_=>{return Err(format!("map row {y} has {:?} at {x}",佡 as char))}}}}let
兎=俖(&mut 乘,"building count")?;let mut 亡=K::new();for _ in 0..兎{let 仞=仞(伮(&mut 乘,"a building")?,"a building")?;亡.push(仞);}let 倅=俖(&mut 乘,"unit count")?;let
mut 丈=K::new();for _ in 0..倅{let 仞=仞(伮(&mut 乘,"a unit")?,"a unit")?;丈.push(仞);}偢(乘,"the turn's input")?;let 傍=亡.iter().find(|偊|偊[0]==0&&偊[1]==侵).ok_or("the bot's own HQ is not among the buildings")?;let
偳=俎(傍[2],傍[3],乽)?;let 丂=U.iter().position(|&仪|仪==偳).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",偳))?;let mut 傤=G::T;for(x,y)in 乊{if
乽.test(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}傤.set(y*Y+x);}let 促=|亍:C|if 亍==0{丂}else{1-丂};let mut l=J{map:他::冿(乽,傤),乄,丘:[G::T;2],丄:[G::T;2],乁:G::T,乶:G::T,丈:[G::T;2],丅:[G::T;3],仏:G::T,亝:[0;Q],下:[0;2],丢:[0;2],両:丂,乛,仯:1,两:None,伉:false,};for
亍 in 0..2{let 什=促(亍);l.丘[什]=且[亍];l.丄[什]=丄[亍];l.下[什]=信[2*亍];l.丢[什]=信[2*亍+1];}let mut 侑=G::T;for[什,乹,x,y]in 亡{let 亍=備(什)?;let 丁=俎(x,y,乽)?;if!且[亍].test(丁){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 侑.test(丁){return Err(format!("two buildings at ({x}, {y})"));}侑.set(丁);match 乹{侵
if 丁==U[促(亍)]=>{}侵=>{return Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}僾=>l.乁.set(丁),儯=>l.乶.set(丁),_=>return Err(format!("unknown building type {}",乹)),}}let
mut 乎=G::T;let mut 侐=0u32;for[什,丌,丅,x,y]in 丈{let 亍=備(什)?;let 丁=俎(x,y,乽)?;if!且[亍].test(丁){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if
乎.test(丁){return Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&丅){return Err(format!("unit level {} is not 1, 2 or 3",丅));}let 丌=M::try_from(丌).map_err(|_|format!("unit id {} is out of range",丌))?;if
乎.iter().any(|丧|l.亝[丧]==丌){return Err(format!("two units have id {}",丌));}乎.set(丁);l.丈[促(亍)].set(丁);l.丅[丅 as C-1].set(丁);l.亝[丁]=丌;侐=侐.max(丌);}if!乎.is_empty(){l.仯=侐.checked_add(1).ok_or_else(||format!("unit id {} is out of range",侐))?;}l.仏=l.丈[丂];l.伉=l.丄==[亭(l.丘[0],U[0]),亭(l.丘[1],U[1])];Ok(l)}}fn
伮<'a>(乘:&mut Lines<'a>,乷:&str)->Result<&'a str,乜>{乘.next().ok_or_else(||format!("the text ends before {}",乷))}fn 偢(mut 乘:Lines<'_>,乷:&str)->Result<(),乜>{match
乘.find(|line|!line.trim().is_empty()){Some(line)=>Err(format!("extra text after the end of {}: {line:?}",乷)),None=>Ok(()),}}fn 仞<const N:C>(line:&str,乷:&str)->Result<[F;N],乜>{let
mut 佨=line.split_whitespace();let mut 傾=[0i64;N];for 丫 in&mut 傾{let 伺=佨.next().ok_or_else(||format!("{}: expected {N} numbers in {line:?}",乷))?;*丫=伺.parse().map_err(|_|format!("{}: {:?} is not an integer",乷,伺))?;}if
佨.next().is_some(){return Err(format!("{}: expected {N} numbers in {line:?}",乷));}Ok(傾)}fn 俖(乘:&mut Lines<'_>,乷:&str)->Result<C,乜>{let[丝]=仞(伮(乘,乷)?,乷)?;C::try_from(丝).ok().filter(|&丝|丝<=Q).ok_or_else(||format!("{}: {} is out of range",乷,丝))}fn
侃(丫:F)->Result<C,乜>{C::try_from(丫).ok().filter(|&丫|丫<Y).ok_or_else(||format!("coordinate {} is off the map",丫))}fn 俎(x:F,y:F,乽:G)->Result<C,乜>{let 丁=侃(y)?*Y+侃(x)?;if
乽.test(丁){return Err(format!("({x}, {y}) is a void cell"));}Ok(丁)}fn 備(什:F)->Result<C,乜>{match 什{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",什)),}}#[derive(Clone,Copy,PartialEq)]enum
以{亘,倊,}#[derive(Clone,Copy)]struct Settings1{俹:I,俸:I,俒:F,仫:F,俛:C,侅:I,俿:O,reserve:O,俜:O,亂:以,fill:O,买:中,}impl Settings1{const DEFAULT:Settings1=Settings1{俹:3,俸:1,俒:4,仫:2,俛:2,侅:2,俿:true,reserve:true,俜:true,亂:以::亘,fill:true,买:中::任,};}const
係:F=1000;const 俁:F=10;fn 倇(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俯(l:&mut J,世:L,万:&mut Vec<L>)->O{let 仇=l.乕(世);if 仇{万.push(世);}仇}fn 俽(l:&mut J,上:C,丣:C,万:&mut
Vec<L>)->O{let Some((丌,_))=l.仓(上)else{return false;};let(x,y)=倇(丣);俯(l,L::云{丌,x,y},万)}fn 凎(l:&J,乏:&仼,乔:&Settings1,丠:C,)->K<C>{let 七=l.両();let 並=乀(l,l.丒(七));let
丛=乀(l,l.丒(1-七));let 亾=l.map().valid.丕(l.丒(0)|l.丒(1));let 傗=|c:C|並[c]!=I::MAX&&丛[c]!=I::MAX;let mut 丶:K<C> =乏.伊().丕(l.丒(七)).iter().filter(|&c|傗(c)).collect();丶.sort_by_key(|&c|(並[c],c));let
mut 乗:K<C> =亾.iter().filter(|&c|傗(c)&&並[c].abs_diff(丛[c])<=乔.俸).collect();乗.sort_by_key(|&c|(並[c].abs_diff(丛[c]),並[c],c));let mut 万:K<C> =K::new();for
丁 in 丶.into_iter().chain(乗){if 万.len()>=丠{break;}let 伂=万.iter().all(|&t|l.map().业(t,丁)>=乔.俹);let 兔=乏.伊().test(丁);if!万.contains(&丁)&&(兔||伂){万.push(丁);}}万}fn
冁(不:&[K<F>])->K<C>{let n=不.len();let 偷=F::MAX/4;let mut u=vec![0i64;n+1];let mut v=vec![0i64;n+1];let mut p=vec![0usize;n+1];let mut 僁=vec![0usize;n+1];for
i in 1..=n{p[0]=i;let mut 仜=0usize;let mut 佚=vec![偷;n+1];let mut 倆=vec![false;n+1];loop{倆[仜]=true;let 偵=p[仜];let mut 仩=偷;let mut 何=0usize;for j in 1..=n{if!倆[j]{let
丽=不[偵-1][j-1]-u[偵]-v[j];if 丽<佚[j]{佚[j]=丽;僁[j]=仜;}if 佚[j]<仩{仩=佚[j];何=j;}}}for j in 0..=n{if 倆[j]{u[p[j]]+=仩;v[j]-=仩;}else{佚[j]-=仩;}}仜=何;if p[仜]==0{break;}}loop{let
何=僁[仜];p[仜]=p[何];仜=何;if 仜==0{break;}}}let mut 万=vec![0usize;n];for j in 1..=n{if p[j]>0{万[p[j]-1]=j-1;}}万}#[derive(Clone,Copy)]enum 仸{佇(C),俀,}fn 亐(l:&J)->G{let
七=l.両();(l.仮(七)&l.么(七,1)).丕(l.丒(七))}fn 冦(l:&J,买:&中)->C{侤(l,买,乭::亘).iter().filter(|c|matches!(c,L::乍{..})).count()}fn 个(丁:C,丮:G)->M{(G::丁(丁).丏()&丮).count()}fn
偫(l:&J,乚:G,与:C,佗:I)->K<[F;Q]>{let 丵=l.map().valid;let mut 丑=[F::MIN;Q];丑[与]=0;let mut 亄=vec![丑];for _ in 0..佗{let mut 丆=丑;for 丁 in 丵.iter(){for n in(G::丁(丁).丏()&丵).iter(){if
丑[n]>F::MIN{let 丫=丑[n]+F::from(乚.test(n));if 丫>丆[丁]{丆[丁]=丫;}}}}丑=丆;亄.push(丑);}亄}fn 傐(l:&J,亄:&[[F;Q]],乚:G,上:C,k:C,)->G{let 丵=l.map().valid;let mut 万=G::T;let
mut 丁=上;let mut k=k.min(亄.len()-1);while k>0&&亄[k][丁]>0{let Some(丆)=(G::丁(丁).丏()&丵).iter().filter(|&n|亄[k-1][n]>F::MIN).max_by_key(|&n|{(F::from(乚.test(n))+亄[k-1][n],std::cmp::Reverse(n),)})else{break;};if
乚.test(丆){万.set(丆);}丁=丆;k-=1;}万}fn 丗(l:&J,乔:&Settings1)->K<L>{let 七=l.両();let 乏=仼::of(l);let mut 专=l.clone();let mut 万=K::new();let 丛=乀(l,l.丒(1-七));let
丈:K<C> =l.亊().iter().collect();let 偭=(l.下(七)/俁).max(0)as C;let 仃=match 乔.亂{以::亘=>冦(l,&乔.买).min(偭),以::倊=>偭,};let mut 佈:K<仸> =丈.iter().map(|&c|仸::佇(c)).collect();佈.extend(std::iter::repeat_n(仸::俀,仃));let
亢=凎(l,&乏,乔,佈.len()+乔.俛);let 凙=亐(l);let 丶=乏.伊();let n=佈.len().max(亢.len());let mut 不=vec![vec![0i64;n];n];for(亜,&与)in 亢.iter().enumerate(){for(佌,仴)in 不[亜].iter_mut().enumerate(){let
Some(&元)=佈.get(佌)else{*仴=係;continue;};let 佾=match 元{仸::佇(丁)=>{let d=l.map().业(丁,与);if d==I::MAX{None}else{Some(F::from(d)-1)}}仸::俀=>凙.iter().map(|c|l.map().业(c,与)).filter(|&d|d!=I::MAX).min().map(F::from),};*仴=match
佾{None=>係,Some(佾)=>{let 丱=F::from(丛[与])-1;let 仫=乔.仫*(佾-丱).max(0);let 俊=if 丶.test(与){乔.俒}else{0};(佾+仫-俊).max(0)}};}}let 充=冁(&不);let mut 俠:K<(C,C)> =K::new();let
mut 倂:K<(F,C)> =K::new();for(亜,&与)in 亢.iter().enumerate(){let 佌=充[亜];if 不[亜][佌]>=係{continue;}match 佈.get(佌){Some(仸::佇(丁))=>俠.push((*丁,与)),Some(仸::俀)=>倂.push((不[亜][佌],与)),None=>{}}}let
mut 丮=l.map().valid.丕(l.丒(0)|l.丒(1));let mut 傄:K<C> =K::new();let mut 供=G::T;let 亿=|丁:C|{let 丅=l.佧(丁).unwrap_or(1);let 佢=丮|l.丒(1-七);(G::丁(丁).丏()&佢&l.么(七,丅)).count()};俠.sort_by_key(|&(丁,与)|{let
共=if 乔.俜{亿(丁)}else{0};(共,l.map().业(丁,与),丁)});for&(上,与)in&俠{let Some(丅)=专.佧(上)else{continue;};let 丳=专.么(七,丅);let d=专.map().业(上,与);let 乚=(丮|专.丒(1-七)).丕(供);let
佗=d.saturating_add(乔.侅);let 亄=偫(&专,乚,与,佗.saturating_sub(1));let 伜=亄[亄.len()-1];let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|伜[c]>F::MIN).max_by_key(|&c|{let
兖=d.saturating_sub(专.map().业(c,与));let 佢=丮.test(c)||专.丒(1-七).test(c);(佢&&乔.俿,F::from(乚.test(c))+伜[c],兖,个(c,丮),std::cmp::Reverse(c),)}).filter(|&c|{丮.test(c)||专.丒(1-七).test(c)||专.map().业(c,与)<d});if
let Some(丣)=丆{if 俽(&mut 专,上,丣,&mut 万){丮.clear(丣);傄.push(上);if 乔.reserve{供|=傐(&专,&亄,乚,丣,亄.len()-1);}}}}let 並=乀(l,l.丒(七));let mut 乆=G::T;for c in 丮.iter(){if
並[c]<=丛[c]{乆.set(c);}}for&上 in&丈{if 傄.contains(&上)||!专.亊().test(上){continue;}let Some(丅)=专.佧(上)else{continue;};let 丳=专.么(七,丅);let 佢=(G::丁(上).丏()&丮&丳).iter().max_by_key(|&c|(个(c,丮),丛[c]==I::MAX,std::cmp::Reverse(c)));if
let Some(丣)=佢{if 俽(&mut 专,上,丣,&mut 万){丮.clear(丣);}continue;}let 丟=[乆&丮,丮].into_iter().find_map(|且|{且.iter().min_by_key(|&c|(专.map().业(上,c),c))});if let
Some(丟)=丟{let d=专.map().业(上,丟);let 丆=(G::丁(上).丏()&丳).iter().filter(|&c|专.map().业(c,丟)<d).min_by_key(|&c|c);if let Some(丣)=丆{俽(&mut 专,上,丣,&mut 万);}}}倂.sort();let
mut 俩=0usize;for&(_,与)in&倂{if 专.下(七)<俁{break;}let 且=亐(&专);let Some(丹)=且.iter().map(|c|专.map().业(c,与)).min()else{break;};let 乚=(丮|专.丒(1-七)).丕(供);let 亄=偫(&专,乚,与,丹.saturating_add(乔.侅));let
伜=亄[亄.len()-1];let 丁=且.iter().filter(|&c|专.map().业(c,与)==丹).max_by_key(|&c|(伜[c],个(c,丮),std::cmp::Reverse(c)));let Some(丁)=丁 else{break;};let(x,y)=倇(丁);if
俯(&mut 专,L::乍{丅:1,x,y},&mut 万){丮.clear(丁);俩+=1;if 乔.reserve{供|=傐(&专,&亄,乚,丁,亄.len()-1);}}}if 乔.fill&&乔.亂==以::亘{while 俩<仃&&专.下(七)>=俁{let 丁=(亐(&专)&丮).iter().max_by_key(|&c|{(个(c,丮),std::cmp::Reverse(丛[c]),std::cmp::Reverse(c),)});let
Some(丁)=丁 else{break;};let(x,y)=倇(丁);if!俯(&mut 专,L::乍{丅:1,x,y},&mut 万){break;}丮.clear(丁);俩+=1;}}万}const 僧:F=15;const 儀:F=6;const 债:F=10;const 儖:I=3;#[derive(Clone,Copy)]struct
中{open:F,侂:F,偙:I,俣:F,侎:F,傀:F,侜:I,偘:F,偗:F,佻:F,伥:F,伵:F,乻:F,伩:F,价:F,传:F,}impl 中{const 任:中=中{open:3,侂:2,偙:12,俣:4,侎:僧,傀:儀,侜:儖,偘:2,偗:2,佻:0,伥:0,伵:0,乻:0,伩:0,价:0,传:0,};const
fn 凨(self,伥:F,伵:F,乻:F)->中{中{伥,伵,乻,..self}}const fn 凧(self,伩:F,价:F)->中{中{伩,价,..self}}}fn 佩(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 乀(l:&J,上:G)->[I;Q]{let mut
乐=[I::MAX;Q];let 丵=l.map().valid;let mut 乗=上&丵;let mut 乎=乗;let mut d=0u8;while!乗.is_empty(){for 丁 in 乗.iter(){乐[丁]=d;}let 丆=(乗.丏()&丵).丕(乎);乎|=丆;乗=丆;d=d.saturating_add(1);}乐}fn
具(l:&J)->I{let 乐=乀(l,l.丒(0));l.丒(1).iter().map(|丁|乐[丁]).min().unwrap_or(I::MAX)}struct 仧<'a>{买:&'a 中,七:C,theirs:[I;Q],伶:[I;Q],free:G,乆:G,ours:G,乊:G,丈:G,}impl
仧<'_>{fn new<'a>(l:&J,买:&'a 中)->仧<'a>{let 七=l.両();let 乁=乀(l,l.丒(七));let 丛=乀(l,l.丒(1-七));let 伶=乀(l,G::丁(U[1-七]));let 丮=l.map().valid.丕(l.丒(0)|l.丒(1));let
mut 乆=G::T;for 丁 in 丮.iter(){if 乁[丁]<=丛[丁]{乆.set(丁);}}仧{买,七,theirs:丛,伶,free:丮,乆,ours:l.丒(七),乊:l.map().乊,丈:l.丈(七),}}fn value(&self,丁:C)->F{let 一=self;let
p=一.买;let 个=F::from((G::丁(丁).丏()&一.free).count());let 亪=p.偙;let 侂=F::from(亪)-F::from(一.theirs[丁].min(亪));let 仪=if p.俣>0{F::from(一.伶[丁].min(30))/p.俣}else{0};let
丘=F::from((G::丁(丁).丏()&一.ours).count());let line=if 丘<=1{p.伵}else{0};let 乻=if 一.乊.test(丁){p.乻}else{0};let 侠=if 个==0{p.伩}else{0};let 价=p.价*(22-F::from(一.伶[丁].min(22)));let
传=p.传*F::from((G::丁(丁).丏()&一.丈).count());p.open*个+p.侂*侂-仪+p.伥*丘-line+乻-侠+价-传}fn 丑(&self,且:G)->P<C>{且.iter().max_by_key(|&丁|(self.value(丁),std::cmp::Reverse(丁)))}fn
俔(&mut self,丁:C){let 一=self;一.free.clear(丁);一.乆.clear(丁);一.ours.set(丁);一.丈.set(丁);}}fn 佞(l:&mut J,世:L,万:&mut Vec<L>)->O{let 仇=l.乕(世);if 仇{万.push(世);}仇}fn
傩(l:&mut J,上:C,丣:C,万:&mut Vec<L>)->O{let Some((丌,_))=l.仓(上)else{return false;};let(x,y)=佩(丣);佞(l,L::云{丌,x,y},万)}fn 凝(h:F,k:F)->F{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-债}fn
冶(l:&J,买:&中)->K<L>{侤(l,买,乭::亘)}#[derive(Clone,Copy,PartialEq)]enum 乭{亘,仕{义:I,丈:I},}fn 侤(l:&J,买:&中,亂:乭)->K<L>{let mut 专=l.clone();let mut 丗=仧::new(l,买);let
mut 万=K::new();亽(&mut 专,&mut 丗,&mut 万);match 亂{乭::亘=>冭(&mut 专,&mut 丗,&mut 万),乭::仕{义,丈}=>{兯(&mut 专,&mut 丗,义,丈,&mut 万)}}万}fn 亽(l:&mut J,丗:&mut 仧<'_>,万:&mut
Vec<L>){let 七=丗.七;let mut 仛:K<C> =K::new();loop{let 丳=l.么(七,1);let mut 伍:P<(M,C)> =None;for 上 in l.亊().iter(){if 仛.contains(&上){continue;}let 亿=(G::丁(上).丏()&丗.free&丳).count();if
亿==0{仛.push(上);}else if 伍.is_none_or(|(n,_)|亿<n){伍=Some((亿,上));}}let Some((_,上))=伍 else{break;};丗.丈.clear(上);match 丗.丑(G::丁(上).丏()&丗.free&丳){Some(丣)if
傩(l,上,丣,万)=>丗.俔(丣),_=>{丗.丈.set(上);仛.push(上);}}}for 上 in 仛{if!l.亊().test(上){continue;}let 与=[丗.乆,丗.free].into_iter().find_map(|且|{且.iter().min_by_key(|&丁|(l.map().业(上,丁),丁))});if
let Some(与)=与{傩(l,上,与,万);}}}fn 冭(l:&mut J,丗:&mut 仧<'_>,万:&mut Vec<L>){let 七=丗.七;let p=丗.买;let h=(p.侎-F::from(l.乛())).max(p.傀);let 凕=(F::from(具(l))-p.偘).max(0)/p.偗.max(1)+p.佻;loop{let
下=l.下(七);let 丈=l.倅(七)as F;let 休=F::from(丗.乆.count());let 丁=丗.丑(l.仮(七)&丗.free&l.么(七,1));let 傻=凝(h,(休/(丈+1)).min(凕));let 偏=丁.is_some()&&下>=债&&傻>0;let 傁=4*h-亵;let
乻=傂(l,丗);let 兑=乻.is_some()&&下>=亵&&傁>0;if 兑&&(!偏||傁>=傻){let(x,y)=佩(乻.unwrap_or_default());if 佞(l,L::仔{x,y},万){continue;}break;}let Some(丁)=丁.filter(|_|偏)else{break;};let(x,y)=佩(丁);if!佞(l,L::乍{丅:1,x,y},万){break;}丗.俔(丁);}}fn
傂(l:&J,丗:&仧<'_>)->P<C>{let 七=丗.七;(l.map().乊&l.丄(七)&l.伀()).iter().filter(|&乻|丗.theirs[乻]>丗.买.侜).min_by_key(|&乻|(l.map().业(U[七],乻),乻))}fn 兯(l:&mut J,丗:&mut
仧<'_>,义:I,丈:I,万:&mut Vec<L>,){let 七=丗.七;for _ in 0..义{let Some(乻)=傂(l,丗)else{break;};let(x,y)=佩(乻);if!佞(l,L::仔{x,y},万){break;}}for _ in 0..丈{let Some(丁)=丗.丑(l.仮(七)&丗.free&l.么(七,1))else{break;};let(x,y)=佩(丁);if!佞(l,L::乍{丅:1,x,y},万){break;}丗.俔(丁);}}fn
乓(l:&J)->O{if l.两().is_some(){return false;}let 七=l.両();let 下=l.下(七);let 串=伖::new(l,七,true);l.丒(1-七).iter().any(|丁|串.不[丁]<=下)}#[derive(Clone,Copy)]struct
乌{书:I,亂:乭,}const 倈:I=I::MAX;const 働:[乭;8]=[乭::亘,乭::仕{义:0,丈:0},乭::仕{义:0,丈:1},乭::仕{义:0,丈:2},乭::仕{义:0,丈:倈,},乭::仕{义:1,丈:0},乭::仕{义:1,丈:1},乭::仕{义:1,丈:倈,},];struct
侯<'a>{主:&'a[中],仭:中,rest:乌,仚:P<乬>,乔:Settings2,}impl 侯<'_>{fn 买(&self,丞:乌)->&中{&self.主[C::from(丞.书)%self.主.len()]}fn 三(&self,l:&J,丞:乌)->K<L>{侤(l,self.买(丞),丞.亂)}}fn
允(l:&J,三:&[L],仭:&中)->(J,O){let mut 丆=l.clone();丆.侗(三);if 丆.两().is_some()||乓(&丆){return(丆,true);}let 乤=冶(&丆,仭);丆.侗(&乤);let 仟=丆.两().is_some()||乓(&丆)||丆.乛()>們;(丆,仟)}fn
冬(l:&J,丙:&[乌],仾:&侯<'_>)->K<Z>{let 七=l.両();let mut 佖=vec![你(l,七)];let mut 于=l.clone();for 丗 in 0..們 as C{let 丞=丙.get(丗).copied().unwrap_or(仾.rest);let 三=仾.三(&于,丞);let(丆,仟)=允(&于,&三,&仾.仭);if
仟{break;}于=丆;佖.push(你(&于,七));}佖}fn 你(l:&J,七:C)->Z{let mut hash:Z=0xcbf29ce484222325;let mut 俪=|伺:Z|hash=(hash^伺).wrapping_mul(0x0100000001b3);for(凍,乖)in[l.丒(七),l.丈(七),l.义()].into_iter().enumerate(){for
丁 in 乖.iter(){俪(((凍 as Z)<<8)|丁 as Z);}俪(0xff);}俪(l.下(七)as Z);hash}enum 亸{佄{临:C,予:C,乂:代,侚:M,},佬(Settings1),}struct 亓{仁:亸,主:K<中>,仭:中,丙:K<乌>,侇:K<Z>,伎:C,丬:M,仟:O,}impl
亓{fn new(仁:亸,主:K<中>,仭:中)->亓{亓{仁,主,仭,丙:K::new(),侇:K::new(),伎:0,丬:0,仟:false,}}fn 冩(&mut self,l:&J)->O{let 一=self;let 凁=matches!(一.仁,亸::佄{..}|亸::佬(_));let
冫=!凁&&一.丬>0&&一.伎>=一.侇.len();if!一.仟&&(冫||乓(l)){一.仟=true;}!一.仟}fn end(&mut self){self.仟=true;}fn 丗(&mut self,l:&J,仚:P<乬>)->K<L>{let 一=self;let 仾=侯{主:&一.主,仭:一.仭,rest:乌{书:0,亂:乭::亘,},仚,乔:Settings2::DEFAULT,};if
let 亸::佬(乔)=一.仁{一.丬+=1;一.伎+=1;return 丗(l,&乔);}let 七=l.両();let 冞=一.侇.get(一.伎)==Some(&你(l,七));let 兮=matches!(一.仁,亸::佄{侚,..}if 侚>0&&l.乛()>=侚);if!冞||兮{let
亚=一.丬==0;一.丙=match 一.仁{亸::佄{临,予,乂,..}=>{let 乂=&乂;let 乱=儏;let mut 乇=丙(l,&一.主,乱,临,予,仚,乂,);乇.resize(临,乱);乇}亸::佬(_)=>K::new(),};一.侇=match 一.仁{亸::佄{..}=>凂(l,&一.主,&一.丙),_=>冬(l,&一.丙,&仾),};一.伎=0;一.丬+=1;}let
丞=一.丙.get(一.伎).copied().unwrap_or(仾.rest);一.伎+=1;仾.三(l,丞)}}fn 凂(l:&J,主:&[中],丙:&[乌])->K<Z>{let 七=l.両();let mut 佖=K::with_capacity(丙.len());let mut 于=l.clone();for&丞
in 丙{if 于.两().is_some(){break;}佖.push(你(&于,七));于=俄(&于,&三(&于,主,丞));}佖}const 們:M=20;const 儱:F=3;#[derive(Clone,Copy)]struct Settings2{临:F,}impl Settings2{const
DEFAULT:Settings2=Settings2{临:儱};}fn 乇(l:&J,上:G)->[I;Q]{let 丵=l.map().valid;let mut 乐=[I::MAX;Q];let mut 乗=上&丵;let mut 乎=乗;let mut d=0u8;while!乗.is_empty(){for
丁 in 乗.iter(){乐[丁]=d;}let 丆=(乗.丏()&丵).丕(乎);乎|=丆;乗=丆;d=d.saturating_add(1);}乐}fn 凡(l:&J,丂:C)->F{let 並=乇(l,l.丄(丂));let 丛=乇(l,l.丄(1-丂));l.map().valid.iter().map(|丁|match
並[丁].cmp(&丛[丁]){_ if 並[丁]==I::MAX=>0,std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}const 儘:[中;27]=主();const
儏:乌=乌{书:16,亂:乭::亘,};const fn 主()->[中;27]{let 伥=[0,2,4];let 伵=[0,3,6];let 价=[0,1,2];let mut 万=[中::任;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let
伩=if g>0||t>0{4}else{0};万[i]=中::任.凨(伥[g],伵[t],0).凧(伩,价[w]);i+=1;}万}#[derive(Default)]struct 侽{且:F,丢:F,下:F,乮:F,丷:F,佥:F,串:F,伓:F,}#[derive(Clone,Copy)]struct
代{且:F,丢:F,下:F,丷:F,乮:F,佥:F,串:F,伓:F,丶:F,伞:O,为:亠,}#[derive(Clone,Copy,PartialEq)]enum 亠{倣,倓(侰),侲{亪:F},仹(仹),倐,}fn 凖(l:&J,丂:C)->[I;Q]{let 並=乀(l,G::丁(U[丂]));let
丛=乀(l,G::丁(U[1-丂]));let mut 今=G::T;let mut 乆=G::T;for c in l.map().valid.iter(){if 並[c]==I::MAX||丛[c]==I::MAX{continue;}if 並[c]==丛[c]{今.set(c);}if 並[c]<=丛[c]{乆.set(c);}}let
d=乀(l,今);let mut 万=[I::MAX;Q];for c in 乆.iter(){万[c]=d[c];}万}fn 兊(l:&J,丂:C,今:&[I;Q])->F{let d=乀(l,l.丄(丂));(0..Q).filter(|&c|今[c]!=I::MAX&&d[c]!=I::MAX).map(|c|match
d[c].cmp(&今[c]){std::cmp::Ordering::Less=>2,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仹{儉,}impl
仹{fn 伸(self,a:F,b:F,d:F)->F{let 仂=(a-b).abs()/2;match self{仹::儉=>a.min(d/2),}}}fn 兲(l:&J,丂:C,保:仹)->[F;Q]{let 並=乀(l,G::丁(U[丂]));let 丛=乀(l,G::丁(U[1-丂]));let
d=F::from(並[U[1-丂]]);let mut 万=[0;Q];for c in 0..Q{if 並[c]!=I::MAX&&丛[c]!=I::MAX{万[c]=保.伸(F::from(並[c]),F::from(丛[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侰{儤(F),}impl 侰{fn 伸(self,仂:F)->F{match self{侰::儤(亦)=>(亦-仂).max(0).pow(2),}}}type 佳=[F;4];fn 冼(l:&J,丂:C)->[F;Q]{struct 伽{丄:G,井:[佫;Q],乳:[佫;Q],size:[F;Q],丷:[F;Q],件:佫,}fn
伒(d:&mut 伽,v:C){d.件+=1;d.井[v]=d.件;d.乳[v]=d.件;d.size[v]=1;for w in(G::丁(v).丏()&d.丄).iter(){if d.井[w]==0{伒(d,w);d.size[v]+=d.size[w];d.乳[v]=d.乳[v].min(d.乳[w]);if
d.乳[w]>=d.井[v]{d.丷[v]+=d.size[w];}}else{d.乳[v]=d.乳[v].min(d.井[w]);}}}let mut d=伽{丄:l.丄(丂),井:[0;Q],乳:[0;Q],size:[0;Q],丷:[0;Q],件:0,};let 乴=U[丂];if d.丄.test(乴){伒(&mut
d,乴);}d.丷[乴]=0;d.丷}fn 冾(l:&J,丂:C)->侽{let 丄=l.丄(丂);let 丷=冼(l,丂);let 伶=乀(l,G::丁(U[1-丂]));let mut 万=侽{且:F::from(丄.count()),丢:l.丢(丂),下:l.下(丂),串:F::MAX,伓:凡(l,丂)/2,..侽::default()};for
丁 in 丄.iter(){if 丷[丁]>0{万.乮+=1;万.丷=万.丷.max(丷[丁]);}if 丁!=U[丂]&&(G::丁(丁).丏()&丄).count()<=1{万.佥+=1;}万.串=万.串.min(F::from(伶[丁]));}万}fn 几(l:&J,丂:C,乂:&代,余:G)->F{let
伆=F::from((l.丒(丂)&余).count());let s=冾(l,丂);let o=乂;o.且*s.且+o.丢*s.丢+o.下*s.下-o.丷*s.丷-o.乮*s.乮-o.佥*s.佥-o.串*s.串.min(30)+o.伓*s.伓+o.丶*伆}fn 伊(l:&J)->G{仼::of(l).伊()}fn
冒(l:&J)->G{let 並=乀(l,G::丁(U[0]));let 丛=乀(l,G::丁(U[1]));let mut 丼=G::T;for c in l.map().valid.iter(){if 並[c]!=I::MAX&&丛[c]!=I::MAX&&並[c].abs_diff(丛[c])<=2{丼.set(c);}}丼}fn
伐(l:&J)->[F;Q]{let a=乀(l,G::丁(U[0]));let b=乀(l,G::丁(U[1]));let mut 万=[F::MAX;Q];for c in 0..Q{if a[c]!=I::MAX&&b[c]!=I::MAX{万[c]=F::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
伛{丶:G,丼:G,书:[F;Q],伐:[F;Q],乗:G,front:[I;Q],}impl 伛{fn of(l:&J,乂:&代)->伛{let 偼=matches!(乂.为,亠::倣);let mut 书=[0;Q];if let 亠::倓(兝)=乂.为{for(w,仂)in 书.iter_mut().zip(伐(l)){*w=if
仂==F::MAX{0}else{兝.伸(仂)};}}if let 亠::仹(保)=乂.为{书=兲(l,l.両(),保);}let(冴,乗)=match 乂.为{亠::侲{..}=>{let r=伐(l);let mut f=G::T;for(c,&仂)in r.iter().enumerate(){if
仂==0{f.set(c);}}(r,f)}_=>([F::MAX;Q],G::T),};伛{书,伐:冴,乗,front:if 乂.为==亠::倐{凖(l,l.両())}else{[I::MAX;Q]},丶:if 乂.丶!=0||偼{仼::of(l).伊()}else{G::T},丼:if 偼{冒(l)}else{G::T},}}}fn
伪(l:&J,丂:C,乂:&代,乏:伛)->佳{let 伴=几(l,丂,乂,乏.丶);match 乂.为{亠::倓(_)|亠::仹(_)=>{let 丄=l.丄(丂);let 凤:F=丄.iter().map(|c|乏.书[c]).sum();[F::from(丄.count()),凤,伴,0]}亠::侲{亪}=>{let
丄=l.丄(丂);let d=乀(l,丄);let 伂:F=乏.乗.iter().map(|c|F::from(d[c]).min(亪)).sum();[F::from(丄.count()),-伂,伴,0]}亠::倐=>[F::from(l.丄(丂).count()),兊(l,丂,&乏.front),伴,0,],亠::倣=>{let
丒=l.丒(丂);let 丶=F::from((丒&乏.丶).count());let 丼=F::from((丒&乏.丼).count());match 乂.为{_=>[F::from(l.丄(丂).count()),丶,丼,伴],}}}}fn 俄(l:&J,三:&[L])->J{let mut 丆=l.clone();丆.侗(三);if
丆.两().is_none(){丆.侗(&[]);}丆}const 倉:I=I::MAX;fn 三(l:&J,主:&[中],丞:乌)->K<L>{if 丞.书==倉{let 乔=Settings1{买:主.first().copied().unwrap_or(中::任),亂:if 丞.亂==乭::亘{以::亘}else{以::倊},..Settings1::DEFAULT};return
丗(l,&乔);}侤(l,&主[C::from(丞.书)%主.len()],丞.亂,)}fn 傓(l:&J,主:&[中],丙:&[乌],乱:乌,临:C,)->J{let mut 于=l.clone();for 丗 in 0..临{if 于.两().is_some(){break;}let 丞=丙.get(丗).copied().unwrap_or(乱);于=俄(&于,&三(&于,主,丞));}于}fn
凇(l:&J,主:&[中],伞:O)->K<(乌,K<L>)>{let mut 万:K<(乌,K<L>)> =K::new();if 伞{for 亂 in[乭::亘,乭::仕{义:0,丈:I::MAX,},]{let 丞=乌{书:倉,亂,};let c=三(l,主,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}for
书 in 0..主.len().min(C::from(I::MAX)){for&亂 in&働{let 丞=乌{书:书 as I,亂,};let c=三(l,主,丞);if!万.iter().any(|(_,丧)|*丧==c){万.push((丞,c));}}}万}fn 先(l:&J,主:&[中],乱:乌,临:C,予:C,仚:P<乬>,乂:&代,)->K<乌>{let
七=l.両();let 佝=||仚.is_some_and(|t|乬::now()>=t);let 乏=伛::of(l,乂);let 仐=|丙:&[乌]|伪(&傓(l,主,丙,乱,临),七,乂,乏);let mut 丑:(佳,K<乌>)=(仐(&[]),K::new());let mut 乗:K<(J,K<乌>)>
=vec![(l.clone(),K::new())];for 京 in 0..临{let mut 仙:K<(佳,J,K<乌>)> =K::new();let mut 乎:HashMap<Z,C> =HashMap::new();for(傅,丙)in&乗{if 佝(){break;}for(丞,c)in
凇(傅,主,乂.伞){let 丆=俄(傅,&c);let mut 俑=丙.clone();俑.push(丞);let v=伪(&丆,七,乂,乏);let 伪=你(&丆,七);match 乎.get(&伪){Some(&丩)if 仙[丩].0>=v=>{}Some(&丩)=>仙[丩]=(v,丆,俑),None=>{乎.insert(伪,仙.len());仙.push((v,丆,俑));}}}}if
仙.is_empty(){break;}仙.sort_by(|a,b|b.0 .cmp(&a.0));仙.truncate(予);let 争=京+1==临||佝();for(i,(_,_,丙))in 仙.iter().take(if 争{予}else{1}).enumerate(){if i>0&&佝(){break;}let
v=仐(丙);if v>丑.0{丑=(v,丙.clone());}}if 争{break;}乗=仙.into_iter().map(|(_,s,p)|(s,p)).collect();}丑.1}fn 丙(l:&J,主:&[中],乱:乌,临:C,冑:C,仚:P<乬>,乂:&代,)->K<乌>{let 七=l.両();let
乏=伛::of(l,乂);let 仐=|丙:&[乌]|伪(&傓(l,主,丙,乱,临),七,乂,乏);let mut 丑:(佳,K<乌>)=(仐(&[]),K::new());let mut 予=2;loop{let 乡=先(l,主,乱,临,予,仚,乂);let v=仐(&乡);if v>丑.0{丑=(v,乡);}let
佝=仚.is_some_and(|t|乬::now()>=t);if 佝||(仚.is_none()&&予>=冑){break;}予*=2;}丑.1}const 僦:C=4+12;fn 临(俤:impl BufRead,mut 侔:impl Write,mut 俆:impl FnMut(&str,&str,M,乬)->乜,)->Result<(),乜>{let
mut 乘=値{傘:俤};let Some(亚)=乘.line()?else{return Ok(());};let mut 伨=format!("{}\n",亚);乘.take(丝(&亚,"mine spot count")?,&mut 伨)?;let mut 丗=0;loop{let Some(亚)=乘.line()?else{return
Ok(());};let 之=乬::now();丗+=1;let mut 亴=format!("{}\n",亚);乘.take(僦-1,&mut 亴)?;for 乷 in["building count","unit count"]{let line=乘.傚()?;let n=丝(&line,乷)?;亴.push_str(&line);亴.push('\n');乘.take(n,&mut
亴)?;}let 俆=俆(&伨,&亴,丗,之);writeln!(侔,"{}",俆).and_then(|()|侔.flush()).map_err(|企|format!("turn {}: cannot write the answer: {}",丗,企))?;}}struct 値<R>{傘:R,}impl<R:BufRead>値<R>{fn
line(&mut self)->Result<P<乜>,乜>{let mut line=乜::new();match self.傘.read_line(&mut line){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(line.trim_end_matches(['\r','\n']).to_string())),Err(企)=>Err(format!("cannot read input: {}",企)),}}fn
傚(&mut self)->Result<乜,乜>{self.line()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:C,亴:&mut String)->Result<(),乜>{for
_ in 0..n{亴.push_str(&self.傚()?);亴.push('\n');}Ok(())}}fn 丝(line:&str,乷:&str)->Result<C,乜>{match line.trim().parse::<C>(){Ok(n)if n<=僶=>Ok(n),_=>Err(format!("bad {} {line:?}",乷)),}}const
僶:C=144;const 儬:F=3;const 僭:F=2;const 僺:C=16;fn 冧(l:&J,万:&mut Vec<L>){let 丂=l.両();let mut 仁=倬{s:l.clone(),丂,丱:1-丂,与:U[1-丂],侍:U[丂],丗:l.乛(),万,};仁.run();}struct
倬<'a>{s:J,丂:C,丱:C,与:C,侍:C,丗:M,万:&'a mut Vec<L>,}fn 侨(丁:C)->(I,I){((丁%Y)as I,(丁/Y)as I)}fn 俫(丌:M,丁:C)->L{let(x,y)=侨(丁);L::云{丌,x,y}}fn 傷(丅:I,丁:C)->L{let(x,y)=侨(丁);L::乍{丅,x,y}}impl
倬<'_>{fn run(&mut self){let 一=self;if 一.佘(){return;}一.亽();if 一.佘(){return;}一.亡();一.仃();}fn 乐(&self,上:C,丣:C)->F{F::from(self.s.map().业(上,丣))}fn 乕(&mut self,世:L)->O{let
亃=self.s.乕(世);if 亃{self.万.push(世);}亃}fn 伹(&self,乃:&J)->O{乃.两()==Some(互::亹(self.丂))}fn 佘(&mut self)->O{let 一=self;if 一.s.两().is_some(){return false;}for
丁 in 一.s.亊().iter(){if 一.乐(丁,一.与)!=1{continue;}let Some((丌,_))=一.s.仓(丁)else{continue;};let 世=俫(丌,一.与);let mut 乃=一.s.clone();if 乃.乕(世)&&一.伹(&乃){return 一.乕(世);}}let
Some(严)=一.兓()else{return false;};let mut 乃=一.s.clone();if!严.iter().all(|&世|乃.乕(世))||!一.伹(&乃){return false;}for 世 in 严{一.乕(世);}true}fn 兓(&self)->P<K<L>>{let
一=self;const 倗:F=F::MAX;let 亱=一.s.乄().亼();let 丳:K<G> =(1..=亱).map(|丅|一.s.么(一.丂,丅)).collect();let 体=|丁:C|{丳.iter().position(|乖|乖.test(丁)).map(|丐|(丐 as I+1,10*(丐
as F+1)))};let 丄=一.s.丄(一.丂);let mut 不=[倗;Q];let mut 也=[C::MAX;Q];let mut 亃=[false;Q];for 丁 in 丄.iter(){不[丁]=0;}loop{let mut 丆:P<C> =None;for 丁 in 0..Q{if!亃[丁]&&不[丁]<倗&&丆.is_none_or(|n|不[丁]<不[n]){丆=Some(丁);}}let
Some(丁)=丆 else{break;};if 不[丁]>一.s.下(一.丂){break;}亃[丁]=true;if 丁==一.与{break;}for&乸 in&一.s.map().丏[0][丁]{if 乸==亷{break;}let 乸=C::from(乸);if 亃[乸]||丄.test(乸){continue;}let
Some((_,仱))=体(乸)else{continue;};if 不[丁]+仱<不[乸]{不[乸]=不[丁]+仱;也[乸]=丁;}}}if 不[一.与]>一.s.下(一.丂){return None;}let mut 严=K::new();let mut 丁=一.与;while!丄.test(丁){let(丅,_)=体(丁)?;严.push(傷(丅,丁));丁=也[丁];}严.reverse();Some(严)}fn
乚(&self,乙:&J)->F{let(七,仵)=(self.丂,self.丱);let 也=&self.s;let 丝=|乖:G|F::from(乖.count());let 丘=丝(乙.丒(七))-丝(也.丒(七));let 仒=丝(也.丒(仵))-丝(乙.丒(仵));let 俨=丝(也.丄(仵))-丝(乙.丄(仵));let
侏=也.伭(仵)-乙.伭(仵);let 义=丝(也.义()&也.丒(仵))-丝(乙.义()&乙.丒(仵));12*丘+20*仒+8*(俨-仒).max(0)+5*侏+25*义}fn 傥(&self,丁:C)->F{let 一=self;let 乻=一.s.map().乊.test(丁);if 乻&&一.s.乄().佽()&&!一.s.丒(一.丂).test(丁){20}else{0}}fn
偣(&self,丠:F)->O{let 一=self;一.s.丈(一.丱).iter().any(|丁|一.乐(丁,一.侍)<=丠)}fn 亽(&mut self){let 一=self;let mut 丈:K<(F,C)> =一.s.亊().iter().map(|丁|(一.乐(丁,一.与),丁)).collect();丈.sort_unstable();for(亯,丁)in
丈{if 一.s.两().is_some(){return;}let Some((丌,丅))=一.s.仓(丁)else{continue;};let 丳=一.s.么(一.丂,丅);let 乸=一.s.map().丏[一.丂][丁];let mut 丑:P<(F,C)> =None;for&丆 in 乸.iter().take_while(|&&丆|丆!=亷){let
丆=C::from(丆);if!丳.test(丆){continue;}let mut 乃=一.s.clone();if!乃.乕(俫(丌,丆)){continue;}let 丫=if 一.伹(&乃){100000}else{一.乚(&乃)+10*(亯-一.乐(丆,一.与))+一.傥(丆)};if 丑.is_none_or(|(亦,_)|丫>亦){丑=Some((丫,丆));}}if
let Some((丫,丆))=丑{if 丫>0{一.乕(俫(丌,丆));}}}}fn 亡(&mut self){let 一=self;if 一.s.两().is_some(){return;}if 一.偣(儬){一.凘();}else{一.义();}}fn 凘(&mut self){let 一=self;if!一.s.乄().伝()||一.s.下(一.丂)<亵{return;}let
乸=一.s.map().丏[一.丂][一.侍];let 且:K<C> =乸.iter().take_while(|&&丁|丁!=亷).map(|&丁|C::from(丁)).collect();let 乁=一.s.丒(一.丂);if 且.iter().any(|&丁|乁.test(丁)&&一.s.乥().test(丁)){return;}for
丁 in 且{let(x,y)=侨(丁);if 一.乕(L::亟{x,y}){return;}}}fn 义(&mut self){let 一=self;if!一.s.乄().佽(){return;}while 一.s.下(一.丂)>=亵{let 丮=一.s.map().乊&一.s.丒(一.丂)&一.s.丄(一.丂)&一.s.伀();let
Some(丁)=丮.iter().min_by_key(|&丁|(一.乐(丁,一.侍),丁))else{return;};let(x,y)=侨(丁);if!一.乕(L::仔{x,y}){return;}}}fn 仃(&mut self){let 一=self;let 傛=if 一.丗<=3{0}else{5};for
_ in 0..僺{if 一.s.两().is_some(){return;}let 下=一.s.下(一.丂);if 下<10{return;}let 冂=一.偣(僭);let 丹=一.s.仮(一.丂);let mut 丑:P<(F,L)> =None;let mut 俺:P<(F,L)> =None;let
mut 偈=G::T;for 丅 in 1..=一.s.乄().亼(){let 丳=一.s.么(一.丂,丅);let 亿=(丹&丳).丕(偈);偈=丳;let 仱=10*F::from(丅);if 仱>下{continue;}for 丁 in 亿.iter(){let 世=傷(丅,丁);let mut
乃=一.s.clone();if!乃.乕(世){continue;}let 乯=乃.下(一.丂);let 丢=乃.丢(一.丂);let 侏=一.s.伭(一.丱)-乃.伭(一.丱);let 兂=if 侏>0&&冂{乯+丢>=0}else{丢>=0&&(乯>=傛||侏>0)};if!兂{continue;}let
乚=一.乚(&乃);let 丫=乚+一.傥(丁)-6*一.乐(丁,一.与)-10*(F::from(丅)-1);if 乚>0{if 丑.is_none_or(|(亦,_)|丫>亦){丑=Some((丫,世));}}else if 丢>=3&&乯>=傛+10&&丅==1{if 俺.is_none_or(|(亦,_)|丫>亦){俺=Some((丫,世));}}}}let
Some((_,世))=丑.or(俺)else{return;};if!一.乕(世){return;}}}}fn 兺(l:&J,万:&mut Vec<L>){万.clear();冧(l,万);}const 亀:F=F::MAX;const 價:C=8;struct 伖{不:[F;Q],也:[I;Q],}fn
位(l:&J,丂:C,亽:O,与:C)->F{做(l,丂,亲(l,丂,亽),与)}fn 做(l:&J,丂:C,亲:G,与:C)->F{let mut 不=亀;侈(l,丂,亲,|丞,new|{if new.test(与){不=10*丞 as F;}不!=亀});不}fn 偛(l:&J,丂:C,亲:G,与:C,丠:F,)->F{let
mut 不=亀;侈(l,丂,亲,|丞,new|{if 10*丞 as F>丠{return true;}if new.test(与){不=10*丞 as F;}不!=亀});不}fn 冯(l:&J,丂:C,亲:G,丿:F,与:C,丠:F,)->(G,F){let mut 乓=G::T;let mut
不=亀;侈(l,丂,亲,|丞,new|{let 丩=10*丞 as F;if 丩>丿&&(丩>丠||不!=亀){return true;}if 丩<=丿{乓|=new;}if 丩<=丠&&不==亀&&new.test(与){不=丩;}不!=亀&&丩+10>丿});(乓.丕(l.丄(丂)),不)}fn
兙(l:&J,丂:C,亽:O,与:C,丠:F,)->F{偛(l,丂,亲(l,丂,亽),与,丠)}fn 冰(l:&J,丂:C,亲:G,丿:F)->G{let mut 乓=G::T;侈(l,丂,亲,|丞,new|{if 10*丞 as F>丿{return true;}乓|=new;false});乓.丕(l.丄(丂))}fn
亲(l:&J,丂:C,亽:O)->G{if 亽&&丂==l.両(){l.亊()}else{G::T}}fn 侈(l:&J,丂:C,亲:G,mut 伒:impl FnMut(C,G)->O,){let 亱=l.乄().亼();let mut 体=[G::T;3];let mut 么=[G::T;3];let
mut 乎=G::T;for 丅 in 1..=亱{let 乖=l.么(丂,丅);么[C::from(丅)-1]=乖;体[C::from(丅)-1]=乖.丕(乎);乎|=乖;}let mut 个=[l.丄(丂),G::T,G::T,G::T];let 冖=亲&l.丈(丂);for 丅 in 1..=亱{let
凓=冖&l.伷(丅);个[0]|=凓.丏()&么[C::from(丅)-1];}let mut 亃=G::T;for 丞 in 0..{let new=个[丞%4].丕(亃);个[丞%4]=G::T;if 伒(丞,new){return;}亃|=new;let 丆=new.丏().丕(亃);for(伜,且)in
体.iter().enumerate(){个[(丞+伜+1)%4]|=丆&*且;}if 个.iter().all(|乖|乖.丕(亃).is_empty()){break;}}}impl 伖{fn new(l:&J,丂:C,亽:O)->伖{let 亱=C::from(l.乄().亼());let mut
丳=[G::T;3];for(丐,乖)in 丳.iter_mut().enumerate().take(亱){*乖=l.么(丂,丐 as I+1);}let 丄=l.丄(丂);let 丏=&l.map().丏[0];let mut 不=[亀;Q];let mut 也=[亷;Q];let mut 个=[0u8;Q];let
mut 丝=0;let mut 傠=G::T;for 丁 in 丄.iter(){不[丁]=0;个[丝]=丁 as I;丝+=1;}if 亽&&丂==l.両(){for 上 in l.亊().iter(){let Some(丅)=l.佧(上)else{continue;};let 乇=G::丁(上).丏()&丳[C::from(丅)-1];for
丁 in 乇.iter(){if 不[丁]!=0{不[丁]=0;个[丝]=丁 as I;丝+=1;}}}}while 丝>0{let mut 丑=0;for 丐 in 1..丝{let(a,b)=(C::from(个[丐]),C::from(个[丑]));if(不[a],a)<(不[b],b){丑=丐;}}let
丁=C::from(个[丑]);丝-=1;个[丑]=个[丝];傠.set(丁);for&丆 in&丏[丁]{if 丆==亷{break;}let 丆=C::from(丆);if 傠.test(丆)||丄.test(丆){continue;}let Some(丅)=丳[..亱].iter().position(|乖|乖.test(丆))else{continue;};let
傶=不[丁]+10*(丅 as F+1);if 傶<不[丆]{if 不[丆]==亀{个[丝]=丆 as I;丝+=1;}不[丆]=傶;也[丆]=丁 as I;}}}伖{不,也}}fn path(&self,与:C)->K<C>{let mut path=K::new();if 与>=Q||self.不[与]==亀{return
path;}let mut 丁=与;while self.也[丁]!=亷{path.push(丁);丁=C::from(self.也[丁]);}path.reverse();path}}struct 佯{三:K<L>,不:F,}fn 冐(l:&J,丂:C,丁:C)->P<I>{(1..=l.乄().亼()).find(|&丅|l.么(丂,丅).test(丁))}fn
决(专:&mut J,七:C,丟:C,丿:F,三:&mut Vec<L>,亳:&mut i64,)->O{loop{if 专.两()==Some(互::亹(七)){return true;}if 专.丒(七).test(丟)&&专.丄(七).test(丟){return true;}let 串=伖::new(专,七,false);let
不=串.不[丟];if 不==亀||*亳+不>丿{return false;}let Some(&丁)=串.path(丟).first()else{return false;};let Some(丅)=冐(专,七,丁)else{return false;};let 世=L::乍{丅,x:(丁%Y)as
I,y:(丁/Y)as I,};if!专.乕(世){return false;}*亳+=10*F::from(丅);三.push(世);}}fn 偅(l:&J,七:C,亢:&[C],丿:F)->P<佯>{let mut 专=l.clone();let mut 三=K::new();let mut 亳=0;for&丟
in 亢{if!决(&mut 专,七,丟,丿,&mut 三,&mut 亳){return None;}}(亳<=丿).then_some(佯{三,不:亳,})}fn 凚(l:&J,七:C,与:C)->F{let 丵=l.map().valid;let 丒=l.丒(七)&丵;let 偓=|mut 丽:G|loop{let
丆=丽|(丽.丏()&丒);if 丆==丽{return 丽;}丽=丆;};let mut 丽=偓(l.丄(七));let mut 乇=0;while!丽.test(与){let new=丽.丏().丕(丽)&丵;if new.is_empty(){return F::MAX/20;}丽=偓(丽|new);乇+=1;}乇}fn
俏(l:&J,与:C,丿:F)->P<佯>{if 丿<0||l.两().is_some()||与>=Q||l.map().乽.test(与){return None;}let 七=l.両();if l.丒(七).test(与)&&l.丄(七).test(与){return Some(佯{三:K::new(),不:0,});}if
10*凚(l,七,与)>丿{return None;}let mut 丑=偅(l,七,&[与],丿);let 亚=伖::new(l,七,false);let mut 乥:K<C> =(l.乥()&l.丒(1-七)).iter().filter(|&乶|乶!=与&&亚.不[乶]!=亀).collect();乥.sort_by_key(|&乶|(l.map().业(乶,与),乶));乥.truncate(價);for
乶 in 乥{if let Some(严)=偅(l,七,&[乶,与],丿){if 丑.as_ref().is_none_or(|亦|严.不<亦.不){丑=Some(严);}}}丑}const 僸:C=20000;struct 佱{三:K<L>,不:F,且:F,丈:F,亡:F,丢:F,丨:F,}struct
侶{且:F,丈:F,亡:F,}fn 偲(l:&J,丂:C)->侶{let 丄=l.丄(丂);let 丈=l.丈(丂)&丄;let 丫=倄(l,丈);侶{且:F::from(丄.count()),丈:丫,亡:F::from(((l.义()|l.乥())&丄).count()),}}struct 倰{七:C,伻:G,也:侶,丢:F,伬:C,丿:F,伯:C,path:K<L>,乡:K<佱>,index:HashMap<佀,C,BuildHasherDefault<DefaultHasher>>,}type
佀=[Z;3];fn 処(mut 乩:佀,丁:C)->佀{乩[丁/64]|=1<<(丁%64);乩}impl 倰{fn 偞(&mut self,专:&J,争:P<C>,仒:佀,不:F,)->O{let 一=self;let 七=一.七;let 亿=match 争{None=>专.仮(七),Some(丁)=>G::丁(丁).丏(),}&一.伻;let
亿=亿.丕(专.丒(七));let mut 丳=[G::T;3];for 丅 in 1..=专.乄().亼(){丳[C::from(丅)-1]=专.么(七,丅);}for 丁 in 亿.iter(){let 亱=C::from(专.乄().亼());let Some(丐)=丳[..亱].iter().position(|乖|乖.test(丁))else{continue;};let
丅=丐 as I+1;let 仱=10*F::from(丅);if 不+仱>一.丿{continue;}if 一.伯>=僸{return false;}一.伯+=1;let mut 丆=专.clone();let 世=L::乍{丅,x:(丁%Y)as I,y:(丁/Y)as I,};if!丆.乕(世){continue;}一.path.push(世);let
伳=処(仒,丁);一.冱(&丆,伳,不+仱);let 兟=一.path.len()<一.伬&&丆.两().is_none();let 典=!兟||一.偞(&丆,Some(丁),伳,不+仱);一.path.pop();if!典{return false;}}true}fn 冱(&mut self,乙:&J,伳:佀,不:F){let
一=self;let 作=1-一.七;let 事=偲(乙,作);let 且=一.也.且-事.且;let 丈=一.也.丈-事.丈;if 且<=0&&丈<=0{return;}let 亡=一.也.亡-事.亡;let 丢=乙.丢(一.七)-一.丢;let 凩=乙.两()==Some(互::亹(一.七));let
丨=if 凩{F::MAX/2}else{3*且+丈+10*亡+2*丢-不};if let Some(&丩)=一.index.get(&伳){if 不>=一.乡[丩].不{return;}}let 丷=佱{三:一.path.clone(),不,且,丈,亡,丢,丨,};match 一.index.get(&伳){Some(&丩)=>一.乡[丩]=丷,None=>{一.index.insert(伳,一.乡.len());一.乡.push(丷);}}}}fn
停(l:&J,伬:C,丿:F,丠:C)->K<佱>{久(l,伬,丿,丠).0}fn 久(l:&J,伬:C,丿:F,丠:C)->(K<佱>,C){if l.两().is_some()||伬==0||丠==0{return(K::new(),0);}let 七=l.両();let 作=1-七;let mut
俵=倰{七,伻:l.丒(作)|l.丒(作).丏(),也:偲(l,作),丢:l.丢(七),伬,丿,伯:0,path:K::new(),乡:K::new(),index:HashMap::default(),};俵.偞(l,None,[0;3],0);let 伯=俵.伯;let mut 乡=俵.乡;乡.sort_by(|a,b|b.丨.cmp(&a.丨).then(a.不.cmp(&b.不)));乡.truncate(丠);(乡,伯)}const
会:F=1000000;const 侸:F=200;fn 俶(l:&J,丂:C)->[F;5]{let 丄=l.丄(丂);let 丈=倄(l,l.丈(丂)&丄);[l.下(丂),3*l.丢(丂),4*F::from(丄.count()),丈,10*F::from((l.乥()&丄).count()),]}fn
倄(l:&J,且:G)->F{(1..=3u8).map(|丅|{10*F::from(丅)*F::from((且&l.伷(丅)).count())}).sum()}fn 乆(l:&J,丂:C)->F{俶(l,丂).iter().sum()}fn 偿(l:&J,丂:C,乺:G)->F{let 丠=l.下(丂)+l.丢(丂)+侸;偨(l,丂,偛(l,丂,乺,U[1-丂],丠),)}fn
偾(l:&J,丂:C,乺:G)->(F,G){let 丿=l.下(丂)+l.丢(丂);let(串,不)=冯(l,丂,乺,丿,U[1-丂],丿+侸,);(偨(l,丂,不),串)}fn 偨(l:&J,丂:C,不:F)->F{if 不==亀{return F::MIN;}l.下(丂)+l.丢(丂)-不}fn
侘(亰:F)->F{亰.clamp(-侸,0)}fn 六(l:&J,丂:C,乺:[G;2],)->(F,[F;2]){let 丧=1-丂;偤(l,丂,||{[偿(l,丂,乺[0]),偿(l,丧,乺[1]),]})}fn 偤(l:&J,丂:C,仍:impl FnOnce()->[F;2],)->(F,[F;2]){let
丧=1-丂;match l.两(){Some(互::亹(凥))=>{return(if 凥==丂{会}else{-会},[0,0])}Some(互::倕)=>return(0,[0,0]),None=>{}}let mut 丨=乆(l,丂)-乆(l,丧);if 丂==l.両(){let mut 丆=l.clone();丆.伣();if
丆.两().is_none()&&兙(&丆,丧,true,U[丂],丆.下(丧))!=亀{丨-=会/2;}}let 仍=仍();(丨+侘(仍[0])-侘(仍[1]),仍)}
