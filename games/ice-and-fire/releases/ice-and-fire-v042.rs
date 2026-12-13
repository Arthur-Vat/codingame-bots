// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 伮=u16;type Y=u32;type Z=u64;type 伆=u128;type 伭=i32;type C=i64;type 乩=f64;type O=bool;type 乞=String;type 乙=Instant;type K<T>=Vec<T>;type
M<T>=Option<T>;use std::cell::RefCell as 侣;use std::cmp::Ordering::Equal as 侤;use std::cmp::Ordering::Greater as 侥;use std::cmp::Ordering::Less as 侦;use
std::cmp::Reverse as 伇;use std::env::var as 兂;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::collections::hash_map::DefaultHasher;use
std::hash::BuildHasherDefault;use std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use
std::time::{Duration,Instant};const 偒:O=true;fn 僓(j:&I,q:F,伨:C,丱:G,乌:C)->O{let 丁=j.两();let 乆=1-丁;let 俲=偒&&乌<=j.不(乆)+2*j.丣(乆).max(0);let 伅=G::q(q)|G::q(q).专();if!俲&&(伅&丱).is_empty(){return
false;}let(x,y)=于(q);let mut 个=j.clone();if!个.义(L::亏{x,y}){return false;}if 侞(&个,丁)<伨{return true;}俲&&佄(&个,乆,false,T[丁])>乌}const 偹:J=2;const 傈:J=1;const
偂:J=2;const 债:O=false;fn 倚(j:&I,乆:F)->[C;P]{傳(j,乆,乭(j,乆))}fn 俜(丨:G,仕:&[C;P])->G{let 伝=丨.iter().map(|q|仕[q]).max();let mut 下=G::Q;for q in 丨.iter(){if Some(仕[q])==伝{下.丧(q);}}下}fn
傷(j:&I,丁:F,僡:G,q:F)->O{let 伞=!j.丛(丁).丌(q)&&!j.丛(1-丁).丌(q);伞&&(G::q(q).专()&僡.东(j.丛(丁))).is_empty()}const 偡:F=4;const 侪:F=5;#[derive(Clone)]enum 丹{令(L),亼(K<L>),}impl
丹{fn 丆(&self)->&[L]{match self{丹::令(丒)=>std::slice::from_ref(丒),丹::亼(丆)=>丆,}}}fn 于(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 俫(j:&I,丈:&mut Vec<丹>){丈.clear();if
j.丟().is_some(){return;}let 丁=j.两();let 亓=j.丶().亜();let mut 丰=[G::Q;4];for 七 in 1..=亓{丰[F::from(七)]=j.乚(丁,七);}for 与 in j.亝().iter(){let Some((丢,七))=j.从(与)else{continue;};let
主=G::q(与).专()&丰[F::from(七)];for 乘 in 主.iter(){let(x,y)=于(乘);丈.push(丹::令(L::亖{丢,x,y}));}}let 不=j.不(丁);let 丂=j.丂(丁);let 乃=j.仜(丁);let 儰=match 偹{0=>乃,1=>{let
伐=j.map().丕.东(丂).专()&丂;乃.东(丂)|伐}_=>乃.东(丂),};for 七 in 1..=亓{let 三=10*C::from(七);if 不<三{break;}let mut 且=儰&丰[F::from(七)];for 僣 in 1..七{且=且.东(丰[F::from(僣)]);}let
儙=债&&七==1&&j.乁()>=伷;for q in 且.iter(){if 儙&&傷(j,丁,丰[1],q){continue;}let(x,y)=于(q);丈.push(丹::令(L::予{七,x,y}));}}if 不>=亢{let 丼=j.丛(丁)&乃&j.仗();if j.丶().伻(){let
mut 丨=丼&j.map().丨;if 丨.count()>=2{丨=俜(丨,&倚(j,1-丁));}for q in 丨.iter(){let(x,y)=于(q);丈.push(丹::令(L::亣{x,y}));}}if j.丶().伎(){let 伐=j.map().丕.东(j.丛(丁)).专();let
且=(丼&伐).东(j.map().丨);let 丱=丱(j,1-丁);let 伨=C::from((丱&j.丂(丁)).count());let 乌=佄(j,1-丁,false,T[丁]);let 乄={G::Q};for q in 且.iter().filter(|&q|{let 伅=G::q(q)|G::q(q).专();!(伅&乄).is_empty()||僓(j,q,伨,丱,乌)}){let(x,y)=于(q);丈.push(丹::令(L::亏{x,y}));}}}let
僒=match 傈{1=>亢,2=>10,_=>C::MAX,};if 不>=僒{let 丱=丱(j,1-丁);let 伞=j.map().丕.东(j.丛(丁)|j.丛(1-丁));for 与 in(j.亝()&丱).iter(){let Some((丢,七))=j.从(与)else{continue;};let
主=G::q(与).专()&丰[F::from(七)]&伞;let(侂,侃)=于(与);let 佈={if j.map().丨.丌(与){continue;}L::亏{x:侂,y:侃}};for 乘 in 主.iter(){let(x,y)=于(乘);丈.push(丹::亼(vec![L::亖{丢,x,y},佈]));}}}if
不>=亢&&j.丶().伎(){僉(j,&丰,丈);}for 临 in 俟(j,侪,不,偡){if 临.丆.len()>1{丈.push(丹::亼(临.丆));}}if let Some(乌)=佺(j,T[1-丁],不){if 乌.丆.len()>1{丈.push(丹::亼(乌.丆));}}}fn 僉(j:&I,丰:&[G;4],丈:&mut
Vec<丹>){let 丁=j.两();let 乆=1-丁;let 丱=丱(j,乆);let 丫=j.丛(丁);let 严=j.丛(乆);let 伐=严.专();let 丨=j.map().丨;for 与 in(j.亝()&丱&j.丂(丁)).iter(){if 丨.丌(与){continue;}let
Some((丢,七))=j.从(与)else{continue;};let 傥=j.map().乎(与,T[乆]);let 主=G::q(与).专()&丰[F::from(七)];let(侂,侃)=于(与);for 乘 in 主.iter(){let 佳=match 偂{1=>丫.丌(乘)&&j.map().乎(乘,T[乆])>傥,2=>丫.丌(乘)&&伐.丌(乘),_=>丫.丌(乘)||(严.丌(乘)&&乘!=T[乆]),};if!佳{continue;}let(x,y)=于(乘);丈.push(丹::亼(vec![L::亖{丢,x,y},L::亏{x:侂,y:侃},]));}}}const
伷:Y=9;const 侷:J=2;const 傔:C=5;fn 乭(j:&I,一:F)->G{侎(j,一,侷)}fn 侎(j:&I,一:F,与:J)->G{let mut 乭=G::Q;if 与>3{return 乭;}for 七 in 与.max(1)..=3{乭|=j.仡(七);}乭&j.丄(一)&j.丂(一)}fn
丱(j:&I,买:F)->G{let 丯=j.不(买)+j.丣(买);儃(j,买,乭(j,买),丯)}fn 仙(j:&I,一:F)->G{丱(j,1-一)&j.丂(一)}fn 侞(j:&I,一:F)->C{C::from(仙(j,一).count())}const 侶:C=4;fn 僨(且:C)->C{且/侶}const
偬:C=100;fn 丩(j:&I,一:F,仙:G)->C{let 丂=j.丂(一);let 俅=j.丩()&丂;let safe=C::from(俅.东(仙).count());let 乄=C::from((俅&仙).count());let 且=C::from(丂.count());let 俋=if
j.乁()<=倿{且/倾+倽}else{僨(且)};俋*safe+俋*偬*乄/100}fn 倢(j:&I,一:F)->C{{return 0;}}const 倿:Y=15;const 倽:C=6;const 倾:C=侶;const 傃:C=2;const 傄:J=3;fn 倫(j:&I,一:F)->C{let
丂=j.丂(一);let 乆={j.丂(1-一)};let[a,b,c]=丂.伫();let[e,f,g]=乆.伫();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^一
as Z).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;let 万=(hash as F)&(俀-1);傞.with(|佸|{let mut 佸=佸.borrow_mut();let 伦=&mut 佸[万];if 伦.0==丂&&伦.1==乆&&伦.2==一
as J+1{return 伦.3;}let 丘={let 丕=j.map().丕;let mut 乃=乆&丕;for _ in 0..傄{乃=(乃|乃.专())&丕;}儺(丂,T[一],乃)};*伦=(丂,乆,一 as J+1,丘);丘})}const 俀:F=1<<15;thread_local!{static
傞:侣<K<(G,G,J,C)>> =侣::new(vec![(G::Q,G::Q,0,0);俀]);}fn 僿(丂:G)->G{let n=丂.余();let s=丂.佚();let e=丂.倕();let w=丂.倖();let 僭=e.余();let 僰=w.余();let 儎=e.佚();let
儣=w.佚();let 僛=[n&僭&e,e&儎&s,s&儣&w,w&僰&n];let 人=|a:G,b:G|(a|b).东(a&b);let 促=|[a,b,c,d]:[G;4]|{let(倐,俎)=(人(a,b),a&b);let(們,俐)=(人(c,d),c&d);let t=倐&們;let 俏=人(俎,俐);(人(倐,們),人(俏,t),(俎&俐)|(t&俏))};let(僔,修,僕)=促([n,e,s,w]);let(傿,俢,僀)=促(僛);let
俈=傿.东(僔);let 倰=人(修,俢);let 傴=人(倰,俈);let 傦=俢.东(修)|俈.东(倰);let 債=人(人(僕,僀),傦);丂&(傴|債)}fn 儺(丂:G,亊:F,乃:G)->C{if!丂.丌(亊){return 0;}let 乲=丂.count();let mut 亴=0i64;let
mut 伝=0i64;for v in(僿(丂)&乃).iter(){if v==亊{continue;}let 乯=丂.东(G::q(v));let mut 乮=G::q(亊);loop{let 丅=(乮|乮.专())&乯;if 丅==乮{break;}乮=丅;}let 临=C::from(乲-1-乮.count());if
临>0{亴+=4;伝=伝.max(4*临);}}(亴+伝)/4}fn 儒(j:&I,一:F)->C{傃*(倫(j,1-一)-倫(j,一))}fn 俠(j:&I,一:F)->C{if j.不(一)+j.丣(一)>=0{return 0;}価(j,j.丄(一)&j.丂(一))}const 偠:C=15;const
傜:[C;2]=[3,1];const 傚:[C;2]=[4,20];fn 儡(j:&I,一:F)->[C;2]{let 丄=j.丄(一)&j.丂(一);[2,3].map(|七|C::from((丄&j.仡(七)).count()))}fn 倡(j:&I,一:F)->C{let[倨,儨]=儡(j,一);let
俉=|七:F|(3-傜[七])*傚[七];-偠*倨+俉(0)*倨+俉(1)*儨}const 偑:C=0;const 偔:C=2;const 偓:C=100;fn 倛(仸:C)->C{if 仸<0{return 0;}偑+偔*仸.min(偓)/2}const 佬:J=2;const 偗:C=2;const
侳:C=4;const 偖:J=3;fn 亳(j:&I,一:F)->C{let 丕=j.map().丕;let mut 丄=G::Q;for 七 in 1..=偖.min(3){丄|=j.仡(七);}let 丄=丄&j.丄(一)&j.丂(一);let mut 亹=丕.东(j.丛(一));let mut
他=G::Q;let mut 主=0;for 乎 in 1..=侳{亹=(亹|亹.专())&丕;let 仃=(丄&亹).东(他);主+=(乎-1)*C::from(仃.count());他|=仃;}主+=侳*C::from(丄.东(他).count());偗*主}const 傏:C=2;const 傌:Y=9;const
傋:C=3;const 傍:O=false;const 傎:C=0;fn 佝(j:&I,一:F)->C{儢(j,一,(傏,傌,傋,傍,傎),)}fn 儢(j:&I,一:F,(丞,与,亮,佈,倃):(C,Y,C,O,C),)->C{if 丞==0||j.乁()<与{return 0;}let 丕=j.map().丕;let
mut 丄=j.丄(一)&j.丂(一)&j.仡(1);if 佈{let mut 乃=j.丄(1-一);for _ in 0..2{乃=(乃|乃.专())&丕;}丄=丄.东(乃);}if 丄==G::Q{return 0;}let 値=j.乚(一,1).东(j.丛(一));let 儉=j.丛(一)|値;let
mut 亹=値;let mut 他=G::Q;let mut 主=0;let mut 倄=0;for 乎 in 1..亮{亹=(亹|亹.专())&儉;let 仃=(丄&亹).东(他);主+=(乎-1)*C::from(仃.count());if 乎==1&&倃!=0&&一==j.两(){倄=C::from((仃&j.亝()).count());}他|=仃;}主+=(亮-1)*C::from(丄.东(他).count());丞*主+倃*倄}fn
亱(j:&I,一:F)->C{{return 0;}}fn 保(j:&I,一:F)->C{{return 0;}}fn 候(j:&I,一:F,仙:G)->C{{return 0;}}const 偛:C=5;const 停:C=6;fn 仇(j:&I,一:F)->C{if j.乁()<伷{return
0;}let 僶=j.丄(一)&j.丂(一)&j.仡(1);停*(C::from(僶.count())-偛).max(0)}const 傝:C=8;fn 乛(j:&I,一:F)->(G,G){let 丂=j.丂(一);let 亚=丂&j.丛(1-一).专();let 乴=j.乴()&丂;(亚,亚&(乴|乴.专()))}fn
倪(j:&I,一:F)->C{傝*C::from(乛(j,一).1 .count())}const 偈:C=4;const 假:C=0;const 偉:Y=14;const 偆:C=2;fn 仢(j:&I,一:F)->C{{return 0;}}struct 侲{丕:G,乸:G,也:G,}thread_local!{static
偊:侣<M<侲>> =const{侣::new(None)};}fn 像(j:&I)->(G,G){偊.with(|q|{let mut 九=q.borrow_mut();let 丕=j.map().丕;if 九.as_ref().is_none_or(|z|z.丕!=丕){let 仟=仟(j);let
mut 乸=G::Q;for c in 丕.iter(){if 仟[c]<=偆{乸.丧(c);}}*九=Some(侲{丕,乸,也:佐(j),});}九.as_ref().map_or((G::Q,G::Q),|z|(z.乸,z.也))})}fn 仂(j:&I,一:F)->C{if j.乁()>偉{return
0;}let(乸,也)=像(j);let mut 乲=0;let 両=|之:G|C::from(之.count());let(丷,严)=(j.丂(一),j.丂(1-一));乲+=偈*(両(丷&乸)-両(严&乸));乲+=假*(両(丷&也)-両(严&也));乲}fn 僌(j:&I,一:F)->C{{return
0;}}const 侽:F=17;const 傟:[C;侽]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];fn 事(你:C,伂:C)->C{if 伂==100{你}else{你*伂/100}}fn 僄(j:&I,一:F)->C{僅(j,一,&傟)}#[inline(always)]fn
僅(j:&I,一:F,w:&[C;侽])->C{let 乭=[侎(j,一,佬),侎(j,1-一,佬),];let 俪=侷==佬;let mut 侔=[G::Q;2];let(丝,亪)=if 俪{俥(j,一,||{let(丫,僸)=俷(j,一,乭[0]);let(严,儦)=俷(j,1-一,乭[1]);侔=[僸,儦];[丫,严]})}else{僆(j,一,乭)};let
倜=倛(亪[0])-倛(亪[1]);if j.丟().is_some(){return 丝+倜;}let mut 丝=丝+事(倜,w[6]);if w[..6].iter().any(|&x|x!=100){let 丫=侘(j,一);let 严=侘(j,1-一);for i in 0..5{let 佔=丫[i]-严[i];丝+=事(佔,w[i])-佔;}let
倈=何(亪[0])-何(亪[1]);丝+=事(倈,w[5])-倈;}let(丫,严)=if 俪{(侔[1]&j.丂(一),侔[0]&j.丂(1-一),)}else{(仙(j,一),仙(j,1-一))};let 伨=C::from(严.count())-C::from(丫.count());丝-佝(j,一)+佝(j,1-一)-亱(j,一)+亱(j,1-一)-保(j,一)+保(j,1-一)-仇(j,一)+仇(j,1-一)-倢(j,一)+倢(j,1-一)+候(j,一,丫)-候(j,1-一,严)+事(-2*俠(j,一)+2*俠(j,1-一),w[7])+事(儒(j,一),w[8])+事(倡(j,一)-
倡(j,1-一),w[9],)+事(-亳(j,一)+亳(j,1-一),w[10])+事(傔*伨/4,w[11])+事(丩(j,一,丫)-丩(j,1-一,严),w[12],)+事(倪(j,一)-倪(j,1-一),w[13])+事(仂(j,一),w[14])+事(仢(j,一),w[15])+事(僌(j,一),w[16])}const
偫:Y=16;const 偙:J=0;const 偀:J=0;const 偁:Y=20;const 傆:J=0;fn 俦(丐:Y)->O{(伷..=偁).contains(&丐)}fn 僙(丐:Y)->O{(伷..=偫).contains(&丐)}fn 儋(j:&I)->G{let 丁=j.两();(j.丂(丁)&j.仗()&j.map().丨).东(丱(j,1-丁))}fn
傲(j:&I)->M<F>{let 丨=儋(j);if 丨.is_empty(){return None;}let 仕=倚(j,1-j.两());俜(丨,&仕).iter().next()}fn 儚(j:&I)->(I,K<L>){let mut 个=j.clone();let mut 丩=K::new();{return(个,丩);}}fn
僚(j:&I)->(I,K<L>){let mut 个=j.clone();let mut 丩=K::new();{return(个,丩);}}fn 儏(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 似(j:&I,丆:&[L])->M<I>{let
mut 丅=j.clone();丆.iter().all(|&c|丅.义(c)).then_some(丅)}fn 儮(j:&I,上:&[L])->K<L>{let 丁=j.两();let mut 上=上.to_vec();for i in 0..上.len(){if!matches!(上[i],L::亏{..}){continue;}let
mut 倮=上.clone();倮.remove(i);let(Some(倭),Some(倯))=(似(j,&上),似(j,&倮))else{continue;};if 侞(&倯,丁)>侞(&倭,丁)||佄(&倯,1-丁,false,T[丁])<佄(&倭,1-丁,false,T[丁]){continue;}let
Some(么)=似(j,&上[..i]).and_then(|丵|傲(&丵))else{continue;};let(x,y)=于(么);let mut 丳=上.clone();丳[i]=L::亣{x,y};if 似(j,&丳).is_some(){上=丳;}}上}struct 傒{兇:備,丄:K<(Y,F,[J;做])>,}const
伯:F=1;const 偾:F=0;const 侭:M<F> =None;const 倻:乩=2000.0;#[derive(Clone,Copy,PartialEq)]enum 亂{仨,伲,侱,}#[derive(Clone,Copy)]struct 伵{二:Y,亃:F,仉:F,仚:亂,丼:O,}const
偮:乩=1000.0;const 偅:伆=50;const 偟:乩=4000.0;const 偞:M<伵> =Some(伵{二:100,亃:2,仉:2,仚:亂::仨,丼:true,});const 偰:M<(C,F)> =Some((15,99));const 偩:F=8*伯;const 偽:F=3*伯;const
偢:F=32*伯;const 偿:Z=300*伯 as Z;const 倹:乩=0.75;const 偎:M<Y> =Some(7);const 偌:O=false;const 偋:C=10;const 偍:Y=6;#[derive(Clone,Copy)]struct 乓{乖:M<乙>,中:M<乙>,乍:M<乙>,亅:Z,}#[derive(Default)]struct
伸{丆:K<L>,佽:F,亦:Z,丙:F,丠:F,俓:F,产:F,丝:M<C>,举:O,借:O,伢:F,}#[derive(Clone)]struct 乷{丆:K<L>,伓:C,}struct 亘{丆:K<L>,业:I,first:M<Z>,丏:M<K<乷>>,}type 代=HashMap<Z,C,BuildHasherDefault<DefaultHasher>>;struct
仦{丁:F,乾:O,丑:乓,亦:Z,仰:代,今:M<K<丹>>,作:O,乐:M<伈>,仭:(F,F),亸:K<(F,C)>,}const 傊:C=0;const 偻:C=25;const 倴:O=true;const 倳:O=false;const 倲:M<J> =None;fn 亸(j:&I,丁:F)->K<(F,C)>{j.丄(1-丁).iter().filter_map(|q|{j.从(q).map(|(_,七)|(q,10*C::from(七)))}).collect()}fn
儆(亸:&[(F,C)],业:&I,丁:F)->C{let(丫,严)=(业.丛(丁),业.丂(1-丁));亸.iter().filter(|&&(q,_)|丫.丌(q)||!严.丌(q)).map(|&(_,三)|三).sum()}fn 傪(j:&I,丙:&[乷],丈:&mut Vec<丹>){let
仉=丙.iter().map(|乑|乑.丆.as_slice());傫(j,仉,(倴,倳,倲),丈,);}fn 傫<'a>(j:&I,仉:impl Iterator<Item=&'a[L]>,(乴,专,七):(O,O,M<J>),丈:&mut Vec<丹>,){let 丁=j.两();let 丷=j.丂(丁);let
mut 众=G::Q;for 乑 in 仉{for 丒 in 乑{if let L::予{x,y,..}|L::亖{x,y,..}=*丒{let q=F::from(y)*U+F::from(x);if 丷.丌(q){众|=G::q(q);}}}}if 众.is_empty(){return;}let
丼=j.仗()&丷;let 不=j.不(丁);let 倉=|丒:L,丈:&mut Vec<丹>|{if!丈.iter().any(|a|a.丆()==[丒]){丈.push(丹::令(丒));}};if 乴&&不>=亢&&j.丶().伎(){let mut 且=众;if 专{且|=众.专();}for
q in(且&丼).东(j.map().丨).iter(){let(x,y)=于(q);倉(L::亏{x,y},丈);}}if let Some(七)=七.filter(|&七|七<=j.丶().亜()){if 不>=10*C::from(七){for q in(众&丼).iter(){let(x,y)=于(q);倉(L::予{七,x,y},丈);}}}}fn
併(j:&mut I,丆:&[L])->O{丆.iter().all(|&丒|j.义(丒))}fn 乼(丆:&[L])->Z{let mut hash:Z=0xcbf29ce484222325;for 丒 in 丆{let(亄,a,b,c)=match*丒{L::亖{丢,x,y}=>(1,Z::from(丢),x,y),L::予{七,x,y}=>(2,Z::from(七),x,y),L::亣{x,y}=>(3,0,x,y),L::亏{x,y}=>(4,0,x,y),};let
伄=亄|a<<8|Z::from(b)<<40|Z::from(c)<<48;hash=(hash^伄).wrapping_mul(0x0100000001b3);}hash}fn 伍(业:&I,乑:&[L])->I{let mut 丅=业.clone();丅.伖();for&丒 in 乑{丅.义(丒);}丅.伖();丅}fn
仄(j:&I)->M<K<L>>{let 丁=j.两();let 丗=T[1-丁];let 伃=|丳:&I|丳.丟()==Some(乶::云(丁));for q in j.亝().iter(){if j.map().乎(q,丗)!=1{continue;}let Some((丢,_))=j.从(q)else{continue;};let(x,y)=于(丗);let
丒=L::亖{丢,x,y};let mut 丳=j.clone();if 丳.义(丒)&&伃(&丳){return Some(vec![丒]);}}let 乌=佺(j,丗,j.不(丁))?;let mut 丳=j.clone();(併(&mut 丳,&乌.丆)&&伃(&丳)).then_some(乌.丆)}fn
儠(j:&I,一:F,乢:C)->O{let 三=俚(j,一,j.丄(一),T[1-一]);三!=乪&&j.不(一)+乢*j.丣(一)>=三}fn 倠(j:&I)->O{let 丁=j.两();{return false;}}impl 仦{fn 俌(&self,业:&I)->O{self.作&&业.丟()!=Some(乶::云(self.丁))&&!儠(业,self.丁,傊)}fn
乿(&self)->O{self.亦>=self.丑.亅||self.丑.乖.is_some_and(|t|乙::now()>=t)}fn 丝(&mut self,业:&I,丙:&[乷],休:C)->C{self.亦+=1;self.佖(业,丙,休)}fn 佖(&self,业:&I,丙:&[乷],休:C)->C{let
l=self;if 业.丟()==Some(乶::云(l.丁)){return 仔;}let 亰=l.亰(业);if 丙.is_empty(){return l.丘(业).saturating_add(亰);}let 休=休.saturating_sub(亰);let mut 仑=C::MAX;for
乑 in 丙{仑=仑.min(l.丘(&伍(业,&乑.丆)));if 仑<=休{break;}}仑.saturating_add(亰)}fn 亰(&self,业:&I)->C{if self.亸.is_empty(){return 0;}儆(&self.亸,业,self.丁)*偻/100}fn 丘(&self,j:&I)->C{let
伽=僄(j,self.丁);match&self.乐{Some(乐)if j.丟().is_none()=>伽+乐.你(j,self.丁),_=>伽,}}fn 佛(&self,亊:&I,乀:&I)->M<傒>{{None}}fn 俄(&self,乤:&mut Vec<丹>){if let Some(乐)=&self.乐{for
僻 in&乐.伢{乤.push(丹::亼(僻.clone()));}}}#[allow(clippy::too_many_arguments)]fn 僺(&mut self,乀:&I,们:C,乤:&[丹],久:&[(C,F)],乫:&mut[O],丙:&[乷],仮:&mut 代,侉:O,)->(M<(F,I,C)>,O){let
mut 下=None;let mut 伾=们;for&(佒,万)in 久{if 乫[万]{continue;}if 侉&&佒!=C::MAX&&佒<=伾-们{return(下,true);}if self.乿(){return(下,false);}乫[万]=true;let 丆=乤[万].丆();let
mut 丅=乀.clone();if!併(&mut 丅,丆)||self.俌(&丅){仮.insert(乼(丆),C::MIN/4);continue;}let 丝=self.丝(&丅,丙,伾);仮.insert(乼(丆),丝-们);if 丝>伾{伾=丝;下=Some((万,丅,丝));}}(下,false)}fn
佀(&mut self,亊:&I,丙:&[乷],伏:&[Z],傮:O)->亘{let l=self;let mut first=None;let mut 乀=亊.clone();let mut 丆=K::new();let mut 们=l.丝(&乀,丙,C::MIN);let mut 仮=代::default();let
mut 乤=K::new();let mut 久=K::new();while 乀.丟().is_none()&&!l.乿(){if 丆.is_empty()&&傮{match&l.今{Some(今)=>乤.clone_from(今),None=>{俫(&乀,&mut 乤);if let Some(乐)=l.乐.as_ref().filter(|g|g.僲){乤.push(丹::亼(乐.上.clone()));}l.俄(&mut
乤);l.今=Some(乤.clone());}}}else{俫(&乀,&mut 乤);l.俄(&mut 乤);}傪(&乀,丙,&mut 乤);let 佛=l.佛(亊,&乀);久.clear();for(万,亙)in 乤.iter().enumerate(){let k=乼(亙.丆());let 佒=仮.get(&k).or(l.仰.get(&k)).copied();久.push((佒.unwrap_or(C::MAX),万));}let
mut 侓=false;if!侓{久.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乫=vec![false;乤.len()];if 丆.is_empty(){for(万,亙)in 乤.iter().enumerate(){乫[万]=伏.contains(&乼(亙.丆()));}}let
mut 下=None;for 侉 in[true,false]{let(乏,儕)=l.僺(&乀,们,&乤,&久,&mut 乫,丙,&mut 仮,侉,);下=乏;if 下.is_some()||!儕{break;}}let Some((万,丅,丝))=下 else{break;};if 丆.is_empty(){first=Some(乼(乤[万].丆()));}丆.extend_from_slice(乤[万].丆());乀=丅;们=丝;}for(k,亩)in
仮{let 俯=l.仰.entry(k).or_insert(亩);*俯=(*俯).max(亩);}亘{丆,业:乀,first,丏:None,}}fn 仉(&self,业:&I)->K<K<L>>{let mut 丅=业.clone();丅.伖();let mut 丈=K::new();if 丅.丟().is_some(){return
丈;}let 乾=丅.两();let 不=丅.不(乾);if let Some(乌)=佺(&丅,T[self.丁],不){丈.push(乌.丆);}for 临 in 俟(&丅,侪+偾,不,偽){丈.push(临.丆);}let mut 俬=K::new();僑(&丅,&mut 俬);丈.push(俬);let
mut 严=仦{丁:乾,乾:true,丑:乓{亅:偿,..self.丑},亦:0,仰:代::default(),今:None,作:false,乐:None,仭:(0,0),亸:K::new(),};丈.push(严.佀(&丅,&[],&[],true).丆);丈.retain(|丆|!丆.is_empty());丈}fn
俆(&self,业:&I)->K<乷>{self.仉(业).into_iter().map(|丆|{let 伓=self.丘(&伍(业,&丆));乷{丆,伓}}).collect()}fn 产(&mut self,亊:&I,亙:&丹,丙:&[乷])->M<亘>{let mut 个=亊.clone();if!併(&mut
个,亙.丆())||self.俌(&个){return None;}self.亦+=1;let 乯=self.佀(&个,丙,&[],false);let mut 丆=亙.丆().to_vec();丆.extend_from_slice(&乯.丆);Some(亘{丆,业:乯.业,first:Some(乼(亙.丆())),丏:None,})}fn
伙(&self,上:&亘,丙:&[乷])->C{let 丝=self.佖(&上.业,丙,C::MIN);match&上.丏{Some(丏)if!丏.is_empty()=>丝.min(self.佖(&上.业,丏,C::MIN)),_=>丝,}}}impl 仦{fn 傹(&mut self,丠:&[亘],乇:&[M<C>],丙:&[乷],(乧,亀):(M<F>,F),丑:乓,举:&mut
乻,)->M<F>{let 乧=乧?;let 儍=|万:F|乇[万].unwrap_or(C::MIN);let mut 久:K<F> =(0..丠.len()).collect();久.sort_by_key(|&万|伇(儍(万)));let mut 亃:K<F> =久.into_iter().take(亀).collect();if!亃.contains(&乧){亃.push(乧);}let
mut 些:K<K<I>> =K::new();for&万 in&亃{let 上=&丠[万];let mut 倝=K::new();if 上.业.丟().is_none(){let mut 乒:K<&[L]> =K::new();let 丏=上.丏.iter().flatten();for 乑 in
丙.iter().chain(丏){if!乒.contains(&乑.丆.as_slice()){乒.push(&乑.丆);倝.push(伍(&上.业,&乑.丆));}}}些.push(倝);}let 乲:F=些.iter().map(K::len).sum();self.仭=(亃.len(),乲);let
mut 乬=乲;let mut 下:M<(C,O,F)> =None;for(乡,&万)in 亃.iter().enumerate(){let mut 乍=if 些[乡].is_empty(){self.伙(&丠[万],丙)}else{C::MAX};for 仚 in&些[乡]{let 丘=self.僜(仚,丑,乬,举);乬-=1;乍=乍.min(丘);}let
乼=(乍,万==乧,伇(乡));let 佷=下.is_none_or(|(d,t,r)|乼>(d,t,伇(r)));if 佷{下=Some((乍,万==乧,乡));}}下.map(|(_,_,乡)|亃[乡])}fn 僜(&self,j:&I,丑:乓,乬:F,举:&mut 乻,)->C{if j.丟().is_some(){return
self.丘(j);}let 二=乬.max(1);let 件=match 丑.乍{Some(乍)=>{let 乽=乙::now();let 仠=乍.saturating_duration_since(乽).div_f64(二 as 乩);乓{乖:Some(乽+仠.mul_f64(0.6)),中:Some(乽+仠),乍:None,亅:Z::MAX,}}None=>乓{乖:None,中:None,乍:None,亅:(丑.亅/二
as Z).max(1),},};let 並=依(j,件,举,None,(None,None));並.丝.unwrap_or_else(||self.丘(j))}}fn 僮(乇:&[M<C>],侖:&[O],(乱,万):(C,F),乃:C,mut 住:impl FnMut(F)->C,)->M<F>{let
mut 仫=(住(万),万);for(世,丝)in 乇.iter().enumerate(){let 佁=丝.is_some_and(|丝|丝>=乱.saturating_sub(乃));if 世==万||!佁||!侖[世]{continue;}let 丘=住(世);if 丘>仫.0{仫=(丘,世);}}(仫.1!=万).then_some(仫.1)}fn
僞(丑:乓,二:Y)->乓{let 乽=乙::now();let 佔=乩::from(二)/100.0;let 临=|t:乙|乽+t.saturating_duration_since(乽).mul_f64(佔);乓{乖:丑.乖.map(临),中:丑.中.map(临),乍:None,亅:(伆::from(丑.亅)*伆::from(二)/100).max(1)as
Z,}}impl 仦{fn 僯(&self,丠:&[亘],乇:&[M<C>],丙:&[乷],(乱,万):(C,F),(乃,仑):(C,F),)->M<F>{let l=self;let 住=|上:&亘|{if 上.业.丟()==Some(乶::云(l.丁)){return 仔;}let 亰=l.亰(&上.业);let
丏=上.丏.as_deref().unwrap_or(&[]);let mut 仐:K<C> =丙.iter().chain(丏).map(|乑|l.丘(&伍(&上.业,&乑.丆))).collect();if 仐.is_empty(){return l.丘(&上.业).saturating_add(亰);}仐.sort_unstable();仐.truncate(仑.max(1));let
仿:C=仐.iter().fold(0i64,|a,&v|a.saturating_add(v));(仿/仐.len()as C).saturating_add(亰)};let 侖:K<O> =丠.iter().map(|上|上.丏.is_some()).collect();僮(乇,&侖,(乱,万),乃,|i|住(&丠[i]))}fn
僟(&self,丠:&[亘],乇:&[M<C>],丙:&[乷],(乧,习):(M<F>,伵),(亨,举):(乓,&mut 乻),)->M<F>{let 乧=乧?;let 仸=Duration::from_secs_f64(偟/1e6*佢().min(100.0),);let 亨=乓{中:亨.中.map(|中|中.checked_sub(仸).unwrap_or(中)),..亨};let
亄=if 习.仚==亂::伲{亂::伲}else{亂::仨};let mut 久:K<F> =(0..丠.len()).filter(|&万|万!=乧&&乇[万].is_some()).collect();久.sort_by_key(|&万|伇(乇[万]));let 亃:K<F> =std::iter::once(乧).chain(久).take(习.亃.max(1)).collect();let
mut 些:K<K<I>> =K::new();for&万 in&亃{let 上=&丠[万];let mut 京:K<(C,I)> =K::new();if 上.业.丟().is_none(){let mut 乒:K<&[L]> =K::new();let 丏=上.丏.iter().flatten();for
乑 in 丙.iter().chain(丏){if!乒.contains(&乑.丆.as_slice()){乒.push(&乑.丆);let 个=伍(&上.业,&乑.丆);京.push((self.丘(&个),个));}}}京.sort_by_key(|(伓,_)|*伓);京.truncate(习.仉.max(1));些.push(京.into_iter().map(|(_,个)|个).collect());}let
乲:F=些.iter().map(K::len).sum();let 儳=if 习.丼{伆::from(亨.亅)*偅/100}else{伆::from(亨.亅)*伆::from(100-习.二.min(100))/100};let 僧=Duration::from_secs_f64(偮/1e6*佢().min(100.0),);let
僁=(儳/乲.max(1)as 伆).max(1)as Z;let mut 乬=乲;let mut 下:M<(C,O,F)> =None;for(乡,&万)in 亃.iter().enumerate(){let mut 乍=if 些[乡].is_empty(){self.伙(&丠[万],丙)}else{C::MAX};let
俨=|乬:F|match 亨.中{Some(中)if 习.丼=>{中.saturating_duration_since(乙::now()).div_f64(乬.max(1)as 乩)>=僧}_=>true,};let mut 亄=亄;let mut 俔=true;if 习.丼&&亄==亂::仨&&!些[乡].is_empty()&&!俨(乬){if
习.仚==亂::侱{亄=亂::伲;}else if 乡==0{return None;}else{乬-=些[乡].len();continue;}}for 仚 in&些[乡]{if 亨.中.is_some_and(|中|乙::now()>=中){return 下.map(|(_,_,乡)|亃[乡]);}if
亄==亂::仨&&!俨(乬){俔=false;乬-=1;continue;}let mut 件=乓{乖:None,中:None,乍:None,亅:僁,};if let Some(中)=亨.中{let 乽=乙::now();let 仠=中.saturating_duration_since(乽).div_f64(乬.max(1)as
乩);let 乖=if 亄==亂::仨{0.6}else{0.9};件.乖=Some(乽+仠.mul_f64(乖));件.中=Some(乽+仠);件.亅=Z::MAX;}let 丘=self.僝(仚,亄,件,举);乬-=1;乍=乍.min(丘);}if!俔{if 乡==0{return None;}continue;}let
乼=(乍,万==乧,伇(乡));let 佷=下.is_none_or(|(d,t,r)|乼>(d,t,伇(r)));if 佷{下=Some((乍,万==乧,乡));}}下.map(|(_,_,乡)|亃[乡])}fn 僝(&self,j:&I,亄:亂,丑:乓,举:&mut 乻)->C{if j.丟().is_some(){return
self.丘(j);}match 亄{亂::仨=>{let 並=依(j,丑,举,None,(None,None));並.丝.unwrap_or_else(||self.丘(j))}亂::伲|亂::侱=>{if 仄(j).is_some(){return 仔;}let mut 串=仦{丁:self.丁,乾:false,丑,亦:0,仰:代::default(),今:None,作:倠(j),乐:None,仭:(0,0),亸:K::new(),};let
上=串.佀(j,&[],&[],true);串.佖(&上.业,&[],C::MIN)}}}}fn 俵(丠:&[亘],业:&I)->M<K<乷>>{丠.iter().find(|p|p.丏.is_some()&&p.业.儌(业)).and_then(|p|p.丏.clone())}fn 儅(乏:&[乷],丙:&mut
Vec<乷>)->O{let 乊:K<_> =丙.iter().map(|r|r.丆.clone()).collect();for 乑 in 乏{if 丙.iter().any(|r|r.丆==乑.丆){continue;}丙.push(乑.clone());}丙.sort_by_key(|乑|乑.伓);丙.truncate(偩);丙.iter().map(|r|&r.丆).ne(&乊)}fn
侜(j:&I,丑:乓,举:&mut 乻)->伸{倥(j,丑,举,None)}fn 倥(j:&I,丑:乓,举:&mut 乻,乐:M<伈>,)->伸{let 倬=僙(j.乁());let 乿=(偀!=0&&俦(j.乁())&&仄(j).is_none()).then(||儚(j)).filter(|(_,丩)|!丩.is_empty());let
乗=乿.as_ref().map_or(j,|(个,_)|个);let 倓=(傆!=0&&俦(j.乁())&&仄(乗).is_none()).then(||儏(乗)).filter(|(_,丄)|!丄.is_empty());let 乗=倓.as_ref().map_or(乗,|(个,_)|个);let
俳=(倬&&偙!=0&&仄(乗).is_none()).then(||僚(乗)).filter(|(_,丩)|!丩.is_empty());let 伽=俳.as_ref().map_or(乗,|(个,_)|个);let mut 並=依(伽,丑,举,乐,(侭,偞));if let Some((_,丩))=俳{並.丆.splice(0..0,丩);}if
let Some((_,丄))=倓{並.丆.splice(0..0,丄);}if let Some((_,丩))=乿{並.丆.splice(0..0,丩);}if 倬&&false{並.丆=儮(j,&並.丆);}並}fn 依(j:&I,丑:乓,举:&mut 乻,乐:M<伈>,(乍,习):(M<F>,M<伵>),)->伸{let
丁=j.两();let mut 並=伸::default();if j.丟().is_some(){return 並;}if let Some(丆)=仄(j){並.丆=丆;並.丝=Some(仔);return 並;}let 丵=|二:乩|match(丑.乖,丑.中){(Some(乖),Some(中))=>Some(乖+(中-乖).mul_f64(二)),_=>None,};if
偎.is_some_and(|丐|j.乁()>=丐){举.业();}if 举.僾(j){let 丆=举.丐(j,丵(0.4));let 傭=丆.iter().any(|丒|{matches!(丒,L::予{..}|L::亣{..}|L::亏{..})});let 亳=偌&&!傭&&j.乁()>=偍&&j.不(丁)>=偋;if!亳{並.举=true;並.丆=丆;return
並;}举.业();}let 亨=丑;let 丑=习.filter(|习|!习.丼).map_or(丑,|习|僞(丑,习.二));let 丵=|二:乩|match(丑.乖,丑.中){(Some(乖),Some(中))=>Some(乖+(中-乖).mul_f64(二)),_=>None,};let mut
串=仦{丁,乾:false,丑:乓{乖:丵(倹),..丑},亦:0,仰:代::default(),今:None,作:倠(j),乐,仭:(0,0),亸:{亸(j,丁)},};let mut 丙=K::new();let mut 丠:K<亘> =K::new();let mut 伏=K::new();let
mut 但=false;let mut 产:K<丹> =K::new();let mut 乗=串.乐.as_ref().filter(|g|g.乗).map(|g|丹::亼(g.上.clone()));while 並.佽<偢&&(丠.is_empty()||!串.乿()){let 侚=match 乗.take(){Some(亙)=>串.产(j,&亙,&丙),None=>None,};let
上=if let Some(上)=侚{上}else if 但{let Some(亙)=产.pop()else{break;};match 串.产(j,&亙,&丙){Some(上)=>上,None=>continue,}}else{串.佀(j,&丙,&伏,true)};並.佽+=1;let 倒=丠.iter().any(|p|p.丆==上.丆);let
first=上.first;let 倞=串.乿();let mut 上=上;let mut 俼=false;if!倞&&!倒{let 乏=俵(&丠,&上.业).unwrap_or_else(||串.俆(&上.业));俼=儅(&乏,&mut 丙);上.丏=Some(乏);}if!倒{丠.push(上);}if
倞{break;}if!俼&&!但{match first{Some(first)=>伏.push(first),None=>{但=true;产=串.今.clone().unwrap_or_default();产.retain(|a|!伏.contains(&乼(a.丆())));let 佛=串.佛(j,j);let
亩=|a:&丹|{串.仰.get(&乼(a.丆())).copied().unwrap_or(C::MIN)};let mut 侓=false;if!侓{产.sort_by_key(亩);}}}}}let 僃=!串.乿();並.产=F::from(但);並.亦=串.亦;並.丙=丙.len();並.丠=丠.len();let
侈=||丑.中.is_some_and(|t|乙::now()>=t);let mut 乇:K<M<C>> =vec![None;丠.len()];for 万 in(0..丠.len()).rev(){if 万+1<丠.len()&&侈(){break;}乇[万]=Some(串.伙(&丠[万],&丙));}let
仝=|乇:&[M<C>]|{let mut 下:M<(C,F)> =None;for(万,丝)in 乇.iter().enumerate().rev(){if let Some(丝)=*丝{if 下.is_none_or(|(乱,_)|丝>乱){下=Some((丝,万));}}}下};let mut
下=仝(&乇);串.丑.乖=丑.中;while let Some((_,万))=下{if 丠[万].丏.is_some()||侈(){break;}let 乏=俵(&丠,&丠[万].业).unwrap_or_else(||串.俆(&丠[万].业));丠[万].丏=Some(乏);並.俓+=1;乇[万]=Some(串.伙(&丠[万],&丙));下=仝(&乇);}if
let(Some((乃,仑)),Some((乱,万)))=(偰,下){if!侈(){if let Some(世)=串.僯(&丠,&乇,&丙,(乱,万),(乃,仑)){下=Some((乇[世].unwrap_or(C::MIN),世));}}}if let Some(习)=习.filter(|习|!习.丼||僃){let
乧=下.map(|(_,万)|万);let 仫=串.僟(&丠,&乇,&丙,(乧,习),(亨,举));if let Some(万)=仫{下=Some((乇[万].unwrap_or(C::MIN),万));}}else if let Some(亀)=乍{let 侚=乙::now();for(万,丝)in
乇.iter_mut().enumerate(){丝.get_or_insert_with(||串.伙(&丠[万],&丙));}下=仝(&乇);let 乧=下.map(|(_,万)|万);let 使=串.傹(&丠,&乇,&丙,(乧,亀),丑,举);if let Some(万)=使{下=Some((乇[万].unwrap_or(C::MIN),万));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乁(),串.仭.0,串.仭.1,J::from(使.is_some()&&使!=乧),侚.elapsed
().as_secs_f64()*1000.0);}並.丝=下.map(|(丝,_)|丝);if let Some((_,万))=下{並.借=串.乐.as_ref().is_some_and(|g|!g.上.is_empty()&&丠[万].丆.starts_with(&g.上));並.伢=串.乐.as_ref().map_or(0,|g|{g.伢.iter().filter(|p|p.iter().all(|c|丠[万].丆.contains(c))).count()});let
mut 乕=j.clone();for&丒 in&丠[万].丆{if 乕.义(丒){並.丆.push(丒);}}}並}fn 僽(丑:&dyn Fn(乙,Y)->乓,mut 举:乻,侇:impl BufRead,体:impl Write,)->Result<(),乞>{let mut 儊=侸::default();乢(侇,体,|仲,井,丐,乗|match
I::read(仲,井,交::佦,丐){Ok(j)=>{let 仵=乐(&j,&mut 儊);let 並=match 仵{Some(乐)=>{倥(&j,丑(乗,丐),&mut 举,Some(乐))}None=>侜(&j,丑(乗,丐),&mut 举),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",丐,並.佽,並.亦,並.丙,並.俓,並.产,J::from(並.借),並.伢,乗.elapsed());傣(&並.丆)}Err(付)=>{eprintln!("plan: cannot read the input: {}"
,付);"WAIT".to_string()}},)}#[derive(Default)]struct 侸{兆:BTreeMap<Y,F>,}struct 伈{上:K<L>,僲:O,乗:O,伢:K<K<L>>,僱:K<(F,C,C)>,倊:C,}impl 伈{fn 你(&self,j:&I,一:F)->C{if
self.倊==0{return 0;}let(丷,严)=(j.丂(一),j.丂(1-一));let mut 乲=0;for&(q,丘,伞)in&self.僱{乲+=if 丷.丌(q){丘}else if 严.丌(q){-丘}else{伞};}self.倊*乲/4}}fn 乐(j:&I,丙:&mut
侸)->M<伈>{let 乽=j.乁();{return None;}}const 做:F=8;enum 倷{元,}struct 備{一:F,d:[J;P],亴:G,佈:G,乸:倷,充:O,不:C,}const 倵:乩=45.0;const 偄:乩=800.0;const 侾:乩=1.0;const
傅:乩=0.6;fn 丑(乗:乙,丐:Y)->乓{if let Some(亅)=兂("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乓{乖:None,中:None,乍:None,亅,};}let
侜=if 丐==1{侾.min(10.0)}else{侾};let 仾=(佢()*侜).min(100.0);let 僬=if 丐==1{偄}else{倵};let 丯=Duration::from_secs_f64(僬/1000.0*仾);let 乍=侭.map(|_|{let 仾=佢().min(100.0);乗+Duration::from_secs_f64(倻/1000.0*仾)});乓{乖:Some(乗+丯.mul_f64(傅)),中:Some(乗+丯),乍,亅:Z::MAX,}}const
偷:F=9;const 偱:亽=亽{且:3,丣:1,不:1,临:2,亴:2,伪:2,丱:6,仢:1,也:0,佶:false,久:偸,};const 偼:Y=0;const 偸:亇=亇::佩{亮:8};const 偶:J=J::MAX;const 偳:C=2;const 傕:仓=仓::侩;const 側:C=18;const
偲:C=0;const 偵:F=32;fn 举()->乻{僷(偵)}fn 僷(亀:F)->乻{let 亠=亾::仧{乢:偷,亀,丸:偱,佗:偼,};let 丮=傂.iter().map(|&乜|丬{佘:偶,亱:偳,佊:側,伺:偲,..乜}).collect();乻::丽(亠,丮,丬::伹).兀(傕)}fn
main(){let 儜=io::stdin();let 儝=io::stdout();if let Err(付)=僽(&丑,举(),儜.lock(),儝.lock()){eprintln!("plan: {}",付);std::process::exit(1);}}const 傖:&str="CG_TIME_SCALE";fn
佢()->乩{價(兂(傖).ok().as_deref())}fn 價(丘:M<&str>)->乩{丘.and_then(|井|井.trim().parse::<乩>().ok()).filter(|仾|仾.is_finite()&&*仾>0.0).unwrap_or(1.0)}const _:()=assert!(偃==16);const
偃:F=16;const 倸:乩=0.4;const 偪:J=4;#[derive(Clone,Copy)]struct 伌{也:G,俒:G,伛:G,}impl 伌{fn 伟(j:&I)->伌{let(a,伒)=倅(j,T[0]);let(b,佅)=倅(j,T[1]);let 乲=a[T[1]];let
僠=伒[T[1]];let mut 九=伌{也:G::Q,俒:G::Q,伛:G::Q,};for q in j.map().丕.iter(){if 伒[q]==J::MAX||佅[q]==J::MAX{continue;}if 伒[q].abs_diff(佅[q])<=1{九.俒.丧(q);}if 伒[q].abs_diff(佅[q])<=偪{九.伛.丧(q);}let
僳=伮::from(伒[q])+伮::from(佅[q])==伮::from(僠);if 乲>0.0&&僳&&q!=T[0]&&q!=T[1]&&a[q]*b[q]/乲>=倸{九.也.丧(q);}}九}fn 佐(&self)->G{self.也&self.伛}}fn 償(j:&I,儘:G)->[J;P]{let
丕=j.map().丕;let mut 丈=[J::MAX;P];let mut 五=儘&丕;let mut 仵=五;let mut 丞=0u8;while!仵.is_empty(){for q in 仵.iter(){丈[q]=丞;}let 丅=(仵.专()&丕).东(五);五|=丅;仵=丅;丞=丞.saturating_add(1);}丈}fn
倅(j:&I,与:F)->([乩;P],[J;P]){let 乔=償(j,G::q(与));let mut 久:K<F> =j.map().丕.iter().filter(|&c|乔[c]!=J::MAX).collect();久.sort_by_key(|&c|乔[c]);let mut 両=[0.0;P];両[与]=1.0;for
q in 久{if q==与{continue;}let 乥=G::q(q).专()&j.map().丕;両[q]=乥.iter().filter(|&n|乔[n]!=J::MAX&&乔[n]+1==乔[q]).map(|n|両[n]).sum();}(両,乔)}const U:F=12;const
P:F=U*U;const 亐:F=4*U;const 亥:Z=(1<<亐)-1;const 估:Z=1|1<<12|1<<24|1<<36;const 佧:Z=估<<11;const 侻:Z=(1<<U)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct G([Z;3]);impl
G{const Q:G=G([0;3]);const 倱:G=G([亥;3]);#[inline]fn q(q:F)->G{let mut 之=G::Q;之.丧(q);之}#[inline]fn 丌(self,q:F)->O{(self.0[q/亐]>>(q%亐))&1!=0}#[inline]fn
丧(&mut self,q:F){self.0[q/亐]|=1<<(q%亐);}#[inline]fn clear(&mut self,q:F){self.0[q/亐]&=!(1<<(q%亐));}#[inline]fn is_empty(self)->O{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
伫(self)->[Z;3]{self.0}#[inline]fn count(self)->Y{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 东(self,世:G)->G{G([self.0[0]&!世.0[0],self.0[1]&!世.0[1],self.0[2]&!世.0[2],])}#[inline]fn
iter(self)->佥{佥{例:self.0,丵:0,}}#[inline]fn 佚(self)->G{let[a,b,c]=self.0;G([(a>>U)|((b&侻)<<(亐-U)),(b>>U)|((c&侻)<<(亐-U)),c>>U,])}#[inline]fn 余(self)->G{let[a,b,c]=self.0;G([(a<<U)&亥,((b<<U)&亥)|(a>>(亐-U)),((c<<U)&亥)|(b>>(亐-U)),])}#[inline]fn
倕(self)->G{let[a,b,c]=self.0;G([(a>>1)&!佧&亥,(b>>1)&!佧&亥,(c>>1)&!佧&亥,])}#[inline]fn 倖(self)->G{let[a,b,c]=self.0;G([(a<<1)&!估&亥,(b<<1)&!估&亥,(c<<1)&!估&亥,])}#[inline]fn
专(self)->G{let l=self;l.佚()|l.余()|l.倕()|l.倖()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,世:G)->G{G([self.0[0]&世.0[0],self.0[1]&世.0[1],self.0[2]&世.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,世:G)->G{G([self.0[0]|世.0[0],self.0[1]|世.0[1],self.0[2]|世.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,世:G){*self=*self|世;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::倱.东(self)}}struct 佥{例:[Z;3],丵:F,}impl Iterator for 佥{type Item=F;#[inline]fn
next(&mut self)->M<F>{let l=self;while l.丵<3{let 低=l.例[l.丵];if 低!=0{l.例[l.丵]=低&(低-1);return Some(l.丵*亐+低.trailing_zeros()as F);}l.丵+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{亖{丢:Y,x:J,y:J},予{七:J,x:J,y:J},亣{x:J,y:J},亏{x:J,y:J},}impl L{fn 儬(&self)->乞{match*self{L::亖{丢,x,y}=>format!("MOVE {} {x} {y}",丢),L::予{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亣{x,y}=>format!("BUILD MINE {x} {y}"),L::亏{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
傣(丆:&[L])->乞{if 丆.is_empty(){return "WAIT".to_string();}let mut 为=乞::with_capacity(16*丆.len());for(万,丒)in 丆.iter().enumerate(){if 万>0{为.push(';');}为.push_str(&丒.儬());}为}#[derive(Clone,Copy,PartialEq,Default)]enum
交{俁,兄,傠,#[default]佦,}impl 交{fn 亜(self)->J{match self{交::俁=>1,_=>3,}}fn 伻(self)->O{matches!(self,交::傠|交::佦)}fn 伎(self)->O{self==交::佦}}const 亗:J=J::MAX;struct
亭{乨:G,丕:G,丨:G,乎:Box<[J]>,专:[[[J;4];P];2],}thread_local!{static 偝:RefCell<M<Arc<亭>>> =const{RefCell::new(None)};}impl 亭{fn 儔(乨:G,丨:G)->Arc<亭>{偝.with(|亵|{let
mut 亵=亵.borrow_mut();if let Some(价)=亵.as_ref(){if 价.乨==乨&&价.丨==丨{return Arc::clone(价);}}let 价=Arc::new(亭::伿(乨,丨));*亵=Some(Arc::clone(&价));价})}fn 伿(乨:G,丨:G)->亭{let
丕=!乨;const 傇:[[(伭,伭);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 专=[[[亗;4];P];2];for(一,主)in 傇.iter().enumerate(){for q in
丕.iter(){let(x,y)=((q%U)as 伭,(q/U)as 伭);let mut 両=0;for&(傽,傾)in 主{let(俾,俿)=(x+傽,y+傾);if(0..U as 伭).contains(&俾)&&(0..U as 伭).contains(&俿){let 丅=俿 as F*U+俾
as F;if 丕.丌(丅){专[一][q][両]=丅 as J;両+=1;}}}}}let mut 乎=vec![亗;P*P].into_boxed_slice();let mut 侒=[0u8;P];for 与 in 丕.iter(){let 介=&mut 乎[与*P..(与+1)*P];介[与]=0;侒[0]=与
as J;let(mut 侄,mut 供)=(0,1);while 侄<供{let q=侒[侄]as F;侄+=1;for&丅 in&专[0][q]{if 丅!=亗&&介[丅 as F]==亗{介[丅 as F]=介[q]+1;侒[供]=丅;供+=1;}}}}亭{乨,丕,丨,乎,专,}}#[inline]fn
乎(&self,与:F,乘:F)->J{self.乎[与*P+乘]}}const 偨:Y=100;const 亢:C=15;const 傛:[C;3]=[1,4,20];const T:[F;2]=[0,P-1];#[derive(Clone,Copy,PartialEq)]enum 乶{云(F),侯,}#[derive(PartialEq)]enum
亁{佯,佮,伶,}#[derive(Clone)]struct I{map:Arc<亭>,丶:交,丏:[G;2],丂:[G;2],丷:G,乳:G,丄:[G;2],七:[G;3],享:G,仏:[Y;P],不:[C;2],丣:[C;2],两:F,乁:Y,仆:Y,丟:M<乶>,仛:O,}impl I{fn
儌(&self,世:&I)->O{let l=self;Arc::ptr_eq(&l.map,&世.map)&&l.丶==世.丶&&l.丏==世.丏&&l.丂==世.丂&&l.丷==世.丷&&l.乳==世.乳&&l.丄==世.丄&&l.七==世.七&&l.享==世.享&&l.仏==世.仏&&l.不==世.不&&l.丣==世.丣&&l.两==世.两&&l.乁==世.乁&&l.仆==世.仆&&l.丟==世.丟}}fn
俭(mut 乮:G,丏:G)->G{loop{let 丅=(乮|乮.专())&丏;if 丅==乮{return 乮;}乮=丅;}}fn 互(丏:G,仱:F)->G{if!丏.丌(仱){return G::Q;}let mut 乮=G::q(仱);loop{let 丅=(乮|乮.专())&丏;if 丅==乮{return
乮;}乮=丅;}}impl I{fn 两(&self)->F{self.两}fn 乁(&self)->Y{self.乁}fn 丟(&self)->M<乶>{self.丟}fn 丶(&self)->交{self.丶}fn 仺(&self,一:F)->C{let l=self;let 丄=l.丄[一];l.不[一]+10*C::from((丄&l.七[0]).count())+20*C::from((丄&l.七[1]).count())+30*C::from((丄&l.七[2]).count())}fn
不(&self,一:F)->C{self.不[一]}fn 丣(&self,一:F)->C{self.丣[一]}fn 侢(&self,一:F)->F{self.丄[一].count()as F}fn map(&self)->&亭{&self.map}fn 丛(&self,一:F)->G{self.丏[一]}fn
丂(&self,一:F)->G{self.丂[一]}fn 丄(&self,一:F)->G{self.丄[一]}fn 从(&self,q:F)->M<(Y,J)>{let l=self;(l.丄[0]|l.丄[1]).丌(q).then(||(l.仏[q],l.侊(q)))}fn 亝(&self)->G{self.丄[self.两]&self.享}fn
丩(&self)->G{self.丷}fn 乴(&self)->G{self.乳}fn 儵(&self,q:F)->M<J>{(q<P&&(self.丄[0]|self.丄[1]).丌(q)).then(||self.侊(q))}fn 仡(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
儛(&mut self,一:F){let l=self;if l.仛{debug_assert_eq!(l.丂,[互(l.丏[0],T[0]),互(l.丏[1],T[1])]);}else{l.丂=[互(l.丏[0],T[0]),互(l.丏[1],T[1])];l.仛=true;}let 傶=l.丄[一].东(l.丂[一]);l.侕(傶);l.俖();l.不[一]+=l.丣[一];if
l.不[一]<0{l.不[一]=0;l.侕(l.丄[一]);}l.享|=l.丄[一];}fn 俖(&mut self){for 一 in 0..2{self.俕(一);}}fn 俕(&mut self,一:F){let l=self;let 丂=l.丂[一];let 丄=丂&l.丄[一];let mut
丣=C::from(丂.count())+4*C::from((丂&l.丷).count());for(七,儷)in 傛.iter().enumerate(){丣-=儷*C::from((丄&l.七[七]).count());}l.丣[一]=丣;}fn 伖(&mut self){let l=self;if
l.丟.is_some(){return;}if l.两==1{if l.乁>=偨{l.丟=Some(match l.仺(0).cmp(&l.仺(1)){侥=>乶::云(0),侦=>乶::云(1),侤=>乶::侯,});return;}l.乁+=1;}l.两=1-l.两;l.儛(l.两);}fn 侑(&mut
self,丆:&[L]){let l=self;if l.丟.is_some(){return;}let 侁=l.仆;for&丒 in 丆{if l.傼(丒,侁){continue;}l.义(丒);if l.丟.is_some(){return;}}l.伖();}fn 傼(&self,丒:L,侁:Y)->O{let
l=self;match 丒{L::亖{丢,x,y}=>{l.仪(x,y).is_none()||丢>=侁||l.俧(l.两,丢).is_none()}L::予{七,x,y}=>{l.仪(x,y).is_none()||七==0||七>l.丶.亜()}L::亣{x,y}|L::亏{x,y}=>{l.仪(x,y).is_none()}}}#[inline]fn
仪(&self,x:J,y:J)->M<F>{let(x,y)=(F::from(x),F::from(y));(x<U&&y<U&&!self.map.乨.丌(y*U+x)).then_some(y*U+x)}fn 俧(&self,一:F,丢:Y)->M<F>{self.丄[一].iter().find(|&q|self.仏[q]==丢)}#[inline]fn
侊(&self,q:F)->J{if self.七[0].丌(q){1}else if self.七[1].丌(q){2}else{3}}fn 傩(&self,乾:F)->G{let 乴=self.乳&self.丏[乾];let 丂=self.丂[乾];乴|(丂&(丂&乴).专())}fn 乚(&self,一:F,七:J)->G{let
l=self;debug_assert!((1..=3).contains(&七));let 乾=1-一;let 丄=l.丄[0]|l.丄[1];let 僂=l.仗();let 儴=match 七{1 if l.丶==交::俁=>l.七[1]|l.七[2],1=>丄,2=>l.七[1]|l.七[2],_=>G::Q,};let
乚=僂|l.丏[乾].东(儴);if 七<3{乚.东(l.傩(乾))}else{乚}}fn 仜(&self,一:F)->G{self.丂[一]|self.丂[一].专()}fn 仗(&self)->G{let l=self;let 丄=l.丄[0]|l.丄[1];let 僗=G::q(T[0])|G::q(T[1]);l.map.丕.东(丄|l.丷|l.乳|僗)}fn
义(&mut self,丒:L)->O{let l=self;if l.丟.is_some(){return false;}let 一=l.两;let 仁=match 丒{L::予{七,x,y}=>l.儯(一,七,x,y),L::亖{丢,x,y}=>l.僪(一,丢,x,y),L::亣{x,y}=>l.伿(一,true,x,y),L::亏{x,y}=>l.伿(一,false,x,y),};let
Some(仁)=仁 else{return false;};match 仁{亁::佯=>{}亁::佮 if l.仛=>{l.丂[一]=俭(l.丂[一],l.丏[一]);}亁::伶 if l.仛=>{l.丂[一]=俭(l.丂[一],l.丏[一]);l.丂[1-一]=互(l.丏[1-一],T[1-一]);}亁::佮=>l.丂[一]=互(l.丏[一],T[一]),亁::伶=>{l.丂=[互(l.丏[0],T[0]),互(l.丏[1],T[1])];}}debug_assert!(!l.仛||l.丂==[互(l.丏[0],T[0]),互(l.丏[1],T[1])]);if
仁==亁::伶{l.俖();}else{l.俕(一);}if!l.丏[0].丌(T[0]){l.丟=Some(乶::云(1));}else if!l.丏[1].丌(T[1]){l.丟=Some(乶::云(0));}true}fn 侕(&mut self,且:G){let l=self;l.丄[0]=l.丄[0].东(且);l.丄[1]=l.丄[1].东(且);for
七 in&mut l.七{*七=七.东(且);}l.享=l.享.东(且);}fn 倣(&mut self,一:F,q:F)->亁{let l=self;l.侕(G::q(q));l.丷.clear(q);l.乳.clear(q);let 乾=1-一;if l.丏[乾].丌(q){l.丏[乾].clear(q);l.丏[一].丧(q);亁::伶}else
if l.丏[一].丌(q){亁::佯}else{l.丏[一].丧(q);亁::佮}}fn 儯(&mut self,一:F,七:J,x:J,y:J)->M<亁>{let l=self;if 七==0||七>l.丶.亜(){return None;}let q=l.仪(x,y)?;let 三=10*C::from(七);if
l.不[一]<三||!l.仜(一).丌(q)||!l.乚(一,七).丌(q){return None;}let 仁=l.倣(一,q);l.倆(一,七,q,l.仆);l.仆=l.仆.saturating_add(1);l.不[一]-=三;Some(仁)}fn 倆(&mut self,一:F,七:J,q:F,丢:Y){self.丄[一].丧(q);self.七[F::from(七)-1].丧(q);self.仏[q]=丢;}fn
僪(&mut self,一:F,丢:Y,x:J,y:J)->M<亁>{let l=self;let 丗=l.仪(x,y)?;let 与=l.俧(一,丢)?;if!l.享.丌(与){return None;}let 七=l.侊(与);let 丰=l.乚(一,七);let 乥=l.map.专[一][与];if
乥.contains(&(丗 as J))&&!丰.丌(丗){return None;}let mut 下=l.map.乎(与,丗);let mut 伔=None;for&丅 in 乥.iter().take_while(|&&丅|丅!=亗){let 丅=F::from(丅);let 乎=l.map.乎(丅,丗);if
乎<下&&丰.丌(丅){下=乎;伔=Some(丅);}}let 伔=伔?;let 仁=l.倣(一,伔);l.丄[一].clear(与);l.七[F::from(七)-1].clear(与);l.享.clear(与);l.倆(一,七,伔,丢);Some(仁)}fn 伿(&mut self,一:F,丷:O,x:J,y:J)->M<亁>{let
l=self;let 佳=if 丷{l.丶.伻()}else{l.丶.伎()};let q=l.仪(x,y)?;let 僴=l.map.丨.丌(q);if!佳||l.不[一]<亢||僴!=丷||!l.丏[一].丌(q)||!l.仜(一).丌(q)||!l.仗().丌(q){return None;}if
丷{l.丷.丧(q);}else{l.乳.丧(q);}l.不[一]-=亢;Some(亁::佯)}}const 偤:C=1000000000;const 佪:C=0;const 偭:C=1;const 傗:C=2;impl I{fn read(仲:&str,丐:&str,丶:交,乁:Y,)->Result<I,乞>{let
mut 丨=K::new();let mut 乂=仲.lines();let 両=佾(&mut 乂,"mine spot count")?;for _ in 0..両{let[x,y]=亶(任(&mut 乂,"a mine spot")?,"a mine spot")?;丨.push((佃(x)?,佃(y)?));}俣(乂,"the initial input")?;let
mut 乂=丐.lines();let mut 侅=[0i64;4];for(丘,乣)in 侅.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侐]=亶(任(&mut 乂,乣)?,乣)?;if 侐.abs()>偤{return
Err(format!("{}: {} is out of range",乣,侐));}*丘=侐;}let mut 乨=G::Q;let mut 且=[G::Q;2];let mut 丂=[G::Q;2];for y in 0..U{let 介=任(&mut 乂,"a map row")?.trim();if
介.len()!=U{return Err(format!("map row {y} is not {} characters: {:?}",U,介));}for(x,伧)in 介.bytes().enumerate(){let q=y*U+x;match 伧{b'#'=>乨.丧(q),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
乺=F::from(伧==b'X'||伧==b'x');且[乺].丧(q);if 伧.is_ascii_uppercase(){丂[乺].丧(q);}}_=>{return Err(format!("map row {y} has {:?} at {x}",伧 as char))}}}}let 催=佾(&mut
乂,"building count")?;let mut 争=K::new();for _ in 0..催{let 亶=亶(任(&mut 乂,"a building")?,"a building")?;争.push(亶);}let 侢=佾(&mut 乂,"unit count")?;let mut 丄=K::new();for
_ in 0..侢{let 亶=亶(任(&mut 乂,"a unit")?,"a unit")?;丄.push(亶);}俣(乂,"the turn's input")?;let 倁=争.iter().find(|俍|俍[0]==0&&俍[1]==佪).ok_or("the bot's own HQ is not among the buildings")?;let
俱=佹(倁[2],倁[3],乨)?;let 一=T.iter().position(|&仱|仱==俱).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",俱))?;let mut 倗=G::Q;for(x,y)in 丨{if
乨.丌(y*U+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}倗.丧(y*U+x);}let 佱=|乺:F|if 乺==0{一}else{1-一};let mut j=I{map:亭::儔(乨,倗),丶,丏:[G::Q;2],丂:[G::Q;2],丷:G::Q,乳:G::Q,丄:[G::Q;2],七:[G::Q;3],享:G::Q,仏:[0;P],不:[0;2],丣:[0;2],两:一,乁,仆:1,丟:None,仛:false,};for
乺 in 0..2{let 亟=佱(乺);j.丏[亟]=且[乺];j.丂[亟]=丂[乺];j.不[亟]=侅[2*乺];j.丣[亟]=侅[2*乺+1];}let mut 倀=G::Q;for[亟,亄,x,y]in 争{let 乺=倌(亟)?;let q=佹(x,y,乨)?;if!且[乺].丌(q){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 倀.丌(q){return Err(format!("two buildings at ({x}, {y})"));}倀.丧(q);match 亄{佪 if q==T[佱(乺)]=>{}佪=>{return
Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}偭=>j.丷.丧(q),傗=>j.乳.丧(q),_=>return Err(format!("unknown building type {}",亄)),}}let mut 乒=G::Q;let
mut 位=0u32;for[亟,丢,七,x,y]in 丄{let 乺=倌(亟)?;let q=佹(x,y,乨)?;if!且[乺].丌(q){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if 乒.丌(q){return
Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 丢=Y::try_from(丢).map_err(|_|format!("unit id {} is out of range",丢))?;if
乒.iter().any(|世|j.仏[世]==丢){return Err(format!("two units have id {}",丢));}乒.丧(q);j.丄[佱(乺)].丧(q);j.七[七 as F-1].丧(q);j.仏[q]=丢;位=位.max(丢);}if!乒.is_empty(){j.仆=位.checked_add(1).ok_or_else(||format!("unit id {} is out of range",位))?;}j.享=j.丄[一];j.仛=j.丂==[互(j.丏[0],T[0]),互(j.丏[1],T[1])];Ok(j)}}fn
任<'a>(乂:&mut Lines<'a>,乣:&str)->Result<&'a str,乞>{乂.next().ok_or_else(||format!("the text ends before {}",乣))}fn 俣(mut 乂:Lines<'_>,乣:&str)->Result<(),乞>{match
乂.find(|为|!为.trim().is_empty()){Some(为)=>Err(format!("extra text after the end of {}: {:?}",乣,为)),None=>Ok(()),}}fn 亶<const N:F>(为:&str,乣:&str)->Result<[C;N],乞>{let
mut 伫=为.split_whitespace();let mut 仐=[0i64;N];for 丘 in&mut 仐{let 伄=伫.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乣,为))?;*丘=伄.parse().map_err(|_|format!("{}: {:?} is not an integer",乣,伄))?;}if
伫.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乣,为));}Ok(仐)}fn 佾(乂:&mut Lines<'_>,乣:&str)->Result<F,乞>{let[両]=亶(任(乂,乣)?,乣)?;F::try_from(両).ok().filter(|&両|両<=P).ok_or_else(||format!("{}: {} is out of range",乣,両))}fn
佃(丘:C)->Result<F,乞>{F::try_from(丘).ok().filter(|&丘|丘<U).ok_or_else(||format!("coordinate {} is off the map",丘))}fn 佹(x:C,y:C,乨:G)->Result<F,乞>{let q=佃(y)?*U+佃(x)?;if
乨.丌(q){return Err(format!("({x}, {y}) is a void cell"));}Ok(q)}fn 倌(亟:C)->Result<F,乞>{match 亟{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亟)),}}const
偐:C=15;const 偯:C=6;const 便:C=10;const 傁:J=3;const 傐:O=false;const 偕:C=0;const fn 佋(一:F)->F{if 一==0{1}else{P-2}}const fn 侟(乹:O,q:F)->F{if 乹{P-1-q}else{q}}fn
儩(乹:O,且:G)->K<F>{let mut 丈:K<F> =且.iter().collect();if 乹{丈.reverse();}丈}#[derive(Clone,Copy)]struct 丬{乄:C,佂:C,俙:J,來:C,佊:C,俹:C,佘:J,俘:C,俗:C,伺:C,仯:C,伀:C,么:C,仳:C,仍:C,亱:C,佞:O,佑:O,佋:C,}impl
丬{const fn 乹(&self,一:F)->O{if 一==1{self.佞}else{self.佑}}const 伹:丬=丬{乄:3,佂:2,俙:12,來:4,佊:偐,俹:偯,佘:傁,俘:2,俗:2,伺:0,仯:0,伀:0,么:0,仳:0,仍:0,亱:0,佞:傐,佑:false,佋:偕,};const
fn 儿(self,仯:C,伀:C,么:C)->丬{丬{仯,伀,么,..self}}const fn 儾(self,仳:C,仍:C)->丬{丬{仳,仍,..self}}}fn 伬(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 书(j:&I,与:G)->[J;P]{let mut
乔=[J::MAX;P];let 丕=j.map().丕;let mut 乛=与&丕;let mut 乒=乛;let mut d=0u8;while!乛.is_empty(){for q in 乛.iter(){乔[q]=d;}let 丅=(乛.专()&丕).东(乒);乒|=丅;乛=丅;d=d.saturating_add(1);}乔}fn
働(j:&I)->J{let 乔=书(j,j.丛(0));j.丛(1).iter().map(|q|乔[q]).min().unwrap_or(J::MAX)}struct 亿<'a>{乜:&'a 丬,丁:F,严:[J;P],企:[J;P],丼:G,买:G,丫:G,丨:G,丄:G,}impl 亿<'_>{fn
丽<'a>(j:&I,乜:&'a 丬)->亿<'a>{let 丁=j.两();let 丷=书(j,j.丛(丁));let 严=书(j,j.丛(1-丁));let 企=书(j,G::q(T[1-丁]));let 丼=j.map().丕.东(j.丛(0)|j.丛(1));let mut 买=G::Q;for
q in 丼.iter(){if 丷[q]<=严[q]{买.丧(q);}}亿{乜,丁,严,企,丼,买,丫:j.丛(丁),丨:j.map().丨,丄:j.丄(丁),}}fn 丘(&self,q:F)->C{let l=self;let p=l.乜;let 乄=C::from((G::q(q).专()&l.丼).count());let
亮=p.俙;let 佂=C::from(亮)-C::from(l.严[q].min(亮));let 仱=if p.來>0{C::from(l.企[q].min(30))/p.來}else{0};let 丏=C::from((G::q(q).专()&l.丫).count());let 为=if 丏<=1{p.伀}else{0};let
么=if l.丨.丌(q){p.么}else{0};let 么=if q==佋(l.丁)&&l.丨.丌(q){么+p.佋}else{么};let 佝=if 乄==0{p.仳}else{0};let 仍=p.仍*(22-C::from(l.企[q].min(22)));let 亱=p.亱*C::from((G::q(q).专()&l.丄).count());p.乄*乄+p.佂*佂-仱+p.仯*丏-为+么-佝+仍-亱}fn
下(&self,且:G)->M<F>{let 儤=self.乜.乹(self.丁);且.iter().max_by_key(|&q|(self.丘(q),伇(侟(儤,q))))}fn 佼(&mut self,q:F){let l=self;l.丼.clear(q);l.买.clear(q);l.丫.丧(q);l.丄.丧(q);}}fn
伣(j:&mut I,丒:L,丈:&mut Vec<L>)->O{let 係=j.义(丒);if 係{丈.push(丒);}係}fn 丞(j:&mut I,与:F,乘:F,丈:&mut Vec<L>)->O{let Some((丢,_))=j.从(与)else{return false;};let(x,y)=伬(乘);伣(j,L::亖{丢,x,y},丈)}fn
儶(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-便}#[derive(Clone,Copy)]enum 乵{伊,亻{丩:J,丄:J},}fn 侠(j:&I,乜:&丬,什:乵)->K<L>{let mut 乕=j.clone();let
mut 丐=亿::丽(j,乜);let mut 丈=K::new();亞(&mut 乕,&mut 丐,&mut 丈);match 什{乵::伊=>儁(&mut 乕,&mut 丐,&mut 丈),乵::亻{丩,丄}=>{僈(&mut 乕,&mut 丐,丩,丄,&mut 丈)}}丈}fn 亞(j:&mut
I,丐:&mut 亿<'_>,丈:&mut Vec<L>){let 丁=丐.丁;let mut 亳:K<F> =K::new();loop{let 丰=j.乚(丁,1);let mut 仝:M<(Y,F)> =None;for 与 in 儩(丐.乜.乹(丁),j.亝()){if 亳.contains(&与){continue;}let
亷=(G::q(与).专()&丐.丼&丰).count();if 亷==0{亳.push(与);}else if 仝.is_none_or(|(n,_)|亷<n){仝=Some((亷,与));}}let Some((_,与))=仝 else{break;};丐.丄.clear(与);match 丐.下(G::q(与).专()&丐.丼&丰){Some(乘)if
丞(j,与,乘,丈)=>丐.佼(乘),_=>{丐.丄.丧(与);亳.push(与);}}}for 与 in 亳{if!j.亝().丌(与){continue;}let 丗=[丐.买,丐.丼].into_iter().find_map(|且|{且.iter().min_by_key(|&q|{(j.map().乎(与,q),侟(丐.乜.乹(丁),q),)})});if
let Some(丗)=丗{丞(j,与,丗,丈);}}}fn 儁(j:&mut I,丐:&mut 亿<'_>,丈:&mut Vec<L>){let 丁=丐.丁;let p=丐.乜;let h=(p.佊-C::from(j.乁())).max(p.俹);let 優=(C::from(働(j))-p.俘).max(0)/p.俗.max(1)+p.伺;loop{let
不=j.不(丁);let 丄=j.侢(丁)as C;let 仠=C::from(丐.买.count());let q=丐.下(j.仜(丁)&丐.丼&j.乚(丁,1));let 倩=儶(h,(仠/(丄+1)).min(優));let 俑=q.is_some()&&不>=便&&倩>0;let 俺=4*h-亢;let
么=俻(j,丐);let 傯=么.is_some()&&不>=亢&&俺>0;if 傯&&(!俑||俺>=倩){let(x,y)=伬(么.unwrap_or_default());if 伣(j,L::亣{x,y},丈){continue;}break;}let Some(q)=q.filter(|_|俑)else{break;};let(x,y)=伬(q);if!伣(j,L::予{七:1,x,y},丈){break;}丐.佼(q);}}fn
俻(j:&I,丐:&亿<'_>)->M<F>{let 丁=丐.丁;(j.map().丨&j.丂(丁)&j.仗()).iter().filter(|&么|丐.严[么]>丐.乜.佘).min_by_key(|&么|{(j.map().乎(T[丁],么),侟(丐.乜.乹(丁),么),)})}fn 僈(j:&mut
I,丐:&mut 亿<'_>,丩:J,丄:J,丈:&mut Vec<L>,){let 丁=丐.丁;for _ in 0..丩{let Some(么)=俻(j,丐)else{break;};let(x,y)=伬(么);if!伣(j,L::亣{x,y},丈){break;}}for _ in 0..丄{let
Some(q)=丐.下(j.仜(丁)&丐.丼&j.乚(丁,1))else{break;};let(x,y)=伬(q);if!伣(j,L::予{七:1,x,y},丈){break;}丐.佼(q);}}fn 五(j:&I)->O{if j.丟().is_some(){return false;}let 丁=j.两();let
不=j.不(丁);let 丱=以::丽(j,丁,true);j.丛(1-丁).iter().any(|q|丱.三[q]<=不)}#[derive(Clone,Copy)]struct 丿{亍:J,什:乵,}const 侧:J=J::MAX;const 倶:[乵;8]=[乵::伊,乵::亻{丩:0,丄:0},乵::亻{丩:0,丄:1},乵::亻{丩:0,丄:2},乵::亻{丩:0,丄:侧,},乵::亻{丩:1,丄:0},乵::亻{丩:1,丄:1},乵::亻{丩:1,丄:侧,},];struct
侬<'a>{丮:&'a[丬],伜:丬,乯:丿,亲:M<乙>,儐:伋,}impl 侬<'_>{fn 乜(&self,丞:丿)->&丬{&self.丮[F::from(丞.亍)%self.丮.len()]}fn 丆(&self,j:&I,丞:丿)->K<L>{侠(j,self.乜(丞),丞.什)}}fn
侗(j:&I,丁:F)->Z{let mut hash:Z=0xcbf29ce484222325;let mut 侌=|伄:Z|hash=(hash^伄).wrapping_mul(0x0100000001b3);for(儥,之)in[j.丛(丁),j.丄(丁),j.丩()].into_iter().enumerate(){for
q in 之.iter(){侌(((儥 as Z)<<8)|q as Z);}侌(0xff);}侌(j.不(丁)as Z);hash}enum 亾{仧{乢:F,亀:F,丸:亽,佗:Y,},}enum 仓{侹,侩,}struct 乻{亠:亾,丮:K<丬>,伜:丬,上:K<丿>,佇:K<Z>,份:F,丠:Y,伩:仓,仇:O,}impl
乻{fn 丽(亠:亾,丮:K<丬>,伜:丬)->乻{乻{亠,丮,伜,上:K::new(),佇:K::new(),份:0,丠:0,伩:仓::侹,仇:false,}}fn 兀(mut self,伩:仓)->乻{self.伩=伩;self}fn 僾(&mut self,j:&I)->O{let l=self;let
儖=matches!(l.亠,亾::仧{..});let 儀=!儖&&l.丠>0&&l.份>=l.佇.len();if!l.仇&&(儀||五(j)){l.仇=true;}!l.仇}fn 业(&mut self){self.仇=true;}fn 丐(&mut self,j:&I,亲:M<乙>)->K<L>{let
l=self;if l.丠==0&&matches!(l.亠,亾::仧{..}){let 丁=j.两();let 傤=match l.伩{仓::侹=>false,仓::侩=>丁==1,};if 傤{let 乹=僩(j,丁);for 乜 in l.丮.iter_mut(){if 丁==1{乜.佞=乹;}else{乜.佑=乹;}}}}let
俞=侬{丮:&l.丮,伜:l.伜,乯:丿{亍:0,什:乵::伊,},亲,儐:伋::值,};let 丁=j.两();let 僵=l.佇.get(l.份)==Some(&侗(j,丁));let 僇=matches!(l.亠,亾::仧{佗,..}if 佗>0&&j.乁()>=佗);if!僵||僇{let first=l.丠==0;l.上=match
l.亠{亾::仧{乢,亀,丸,..}=>{let 丸=&丸;let 乯=傀;let mut 主=上(j,&l.丮,乯,乢,亀,亲,丸,);主.resize(乢,乯);主}};l.佇=match l.亠{亾::仧{..}=>儗(j,&l.丮,&l.上),};l.份=0;l.丠+=1;}let 丞=l.上.get(l.份).copied().unwrap_or(俞.乯);l.份+=1;俞.丆(j,丞)}}fn
儗(j:&I,丮:&[丬],上:&[丿])->K<Z>{let 丁=j.两();let mut 俴=K::with_capacity(上.len());let mut 亡=j.clone();for&丞 in 上{if 亡.丟().is_some(){break;}俴.push(侗(&亡,丁));亡=佲(&亡,&丆(&亡,丮,丞));}俴}const
傘:C=3;struct 伋{乢:C,}impl 伋{const 值:伋=伋{乢:傘};}fn 主(j:&I,与:G)->[J;P]{let 丕=j.map().丕;let mut 乔=[J::MAX;P];let mut 乛=与&丕;let mut 乒=乛;let mut d=0u8;while!乛.is_empty(){for
q in 乛.iter(){乔[q]=d;}let 丅=(乛.专()&丕).东(乒);乒|=丅;乛=丅;d=d.saturating_add(1);}乔}fn 儹(j:&I,一:F)->C{let 丫=主(j,j.丂(一));let 严=主(j,j.丂(1-一));j.map().丕.iter().map(|q|match
丫[q].cmp(&严[q]){_ if 丫[q]==J::MAX=>0,侦=>2,侤=>1,侥=>0,}).sum()}const 傂:[丬;27]=丮();const 傀:丿=丿{亍:16,什:乵::伊,};const fn 丮()->[丬;27]{let 仯=[0,2,4];let 伀=[0,3,6];let
仍=[0,1,2];let mut 丈=[丬::伹;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 仳=if g>0||t>0{4}else{0};丈[i]=丬::伹.儿(仯[g],伀[t],0).儾(仳,仍[w]);i+=1;}丈}#[derive(Default)]struct
佰{且:C,丣:C,不:C,亴:C,临:C,伪:C,丱:C,仢:C,}#[derive(Clone,Copy)]struct 亽{且:C,丣:C,不:C,临:C,亴:C,伪:C,丱:C,仢:C,也:C,佶:O,久:亇,}#[derive(Clone,Copy,PartialEq)]enum 亇{侴,侫(佨),佩{亮:C},仒(仒),侨,}fn
儫(j:&I,一:F)->[J;P]{let 丫=书(j,G::q(T[一]));let 严=书(j,G::q(T[1-一]));let mut 亚=G::Q;let mut 买=G::Q;for c in j.map().丕.iter(){if 丫[c]==J::MAX||严[c]==J::MAX{continue;}if
丫[c]==严[c]{亚.丧(c);}if 丫[c]<=严[c]{买.丧(c);}}let d=书(j,亚);let mut 丈=[J::MAX;P];for c in 买.iter(){丈[c]=d[c];}丈}fn 储(j:&I,一:F,亚:&[J;P])->C{let d=书(j,j.丂(一));(0..P).filter(|&c|亚[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亚[c]){侦=>2,侤=>1,侥=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仒{偺,}impl 仒{fn 伂(self,a:C,b:C,d:C)->C{let 仞=(a-b).abs()/2;match self{仒::偺=>a.min(d/2),}}}fn
僋(j:&I,一:F,侀:仒)->[C;P]{let 丫=书(j,G::q(T[一]));let 严=书(j,G::q(T[1-一]));let d=C::from(丫[T[1-一]]);let mut 丈=[0;P];for c in 0..P{if 丫[c]!=J::MAX&&严[c]!=J::MAX{丈[c]=侀.伂(C::from(丫[c]),C::from(严[c]),d);}}丈}#[derive(Clone,Copy,PartialEq)]enum
佨{傑(C),}impl 佨{fn 伂(self,仞:C)->C{match self{佨::傑(乱)=>(乱-仞).max(0).pow(2),}}}type 伴=[C;4];fn 儑(j:&I,一:F)->[C;P]{struct 侮{丂:G,伕:[伮;P],仅:[伮;P],伥:[C;P],临:[C;P],佡:伮,}fn
佣(d:&mut 侮,v:F){d.佡+=1;d.伕[v]=d.佡;d.仅[v]=d.佡;d.伥[v]=1;for w in(G::q(v).专()&d.丂).iter(){if d.伕[w]==0{佣(d,w);d.伥[v]+=d.伥[w];d.仅[v]=d.仅[v].min(d.仅[w]);if
d.仅[w]>=d.伕[v]{d.临[v]+=d.伥[w];}}else{d.仅[v]=d.仅[v].min(d.伕[w]);}}}let mut d=侮{丂:j.丂(一),伕:[0;P],仅:[0;P],伥:[0;P],临:[0;P],佡:0,};let 亊=T[一];if d.丂.丌(亊){佣(&mut
d,亊);}d.临[亊]=0;d.临}fn 儓(j:&I,一:F)->佰{let 丂=j.丂(一);let 临=儑(j,一);let 企=书(j,G::q(T[1-一]));let mut 丈=佰{且:C::from(丂.count()),丣:j.丣(一),不:j.不(一),丱:C::MAX,仢:儹(j,一)/2,..佰::default()};for
q in 丂.iter(){if 临[q]>0{丈.亴+=1;丈.临=丈.临.max(临[q]);}if q!=T[一]&&(G::q(q).专()&丂).count()<=1{丈.伪+=1;}丈.丱=丈.丱.min(C::from(企[q]));}丈}fn 儸(j:&I,一:F,丸:&亽,伛:G)->C{let
僖=C::from((j.丛(一)&伛).count());let s=儓(j,一);let o=丸;o.且*s.且+o.丣*s.丣+o.不*s.不-o.临*s.临-o.亴*s.亴-o.伪*s.伪-o.丱*s.丱.min(30)+o.仢*s.仢+o.也*僖}fn 佐(j:&I)->G{伌::伟(j).佐()}fn
僦(j:&I)->G{let 丫=书(j,G::q(T[0]));let 严=书(j,G::q(T[1]));let mut 乸=G::Q;for c in j.map().丕.iter(){if 丫[c]!=J::MAX&&严[c]!=J::MAX&&丫[c].abs_diff(严[c])<=2{乸.丧(c);}}乸}fn
仟(j:&I)->[C;P]{let a=书(j,G::q(T[0]));let b=书(j,G::q(T[1]));let mut 丈=[C::MAX;P];for c in 0..P{if a[c]!=J::MAX&&b[c]!=J::MAX{丈[c]=C::from(a[c].abs_diff(b[c]))/2;}}丈}#[derive(Clone,Copy)]struct
仩{也:G,乸:G,亍:[C;P],仟:[C;P],乛:G,亚:[J;P],}impl 仩{fn 伟(j:&I,丸:&亽)->仩{let 俶=matches!(丸.久,亇::侴);let mut 亍=[0;P];if let 亇::侫(傸)=丸.久{for(w,仞)in 亍.iter_mut().zip(仟(j)){*w=if
仞==C::MAX{0}else{傸.伂(仞)};}}if let 亇::仒(侀)=丸.久{亍=僋(j,j.两(),侀);}let(儈,乛)=match 丸.久{亇::佩{..}=>{let r=仟(j);let mut f=G::Q;for(c,&仞)in r.iter().enumerate(){if
仞==0{f.丧(c);}}(r,f)}_=>([C::MAX;P],G::Q),};仩{亍,仟:儈,乛,亚:if 丸.久==亇::侨{儫(j,j.两())}else{[J::MAX;P]},也:if 丸.也!=0||俶{伌::伟(j).佐()}else{G::Q},乸:if 俶{僦(j)}else{G::Q},}}}fn
仴(j:&I,一:F,丸:&亽,九:仩)->伴{let 仿=儸(j,一,丸,九.也);match 丸.久{亇::侫(_)|亇::仒(_)=>{let 丂=j.丂(一);let 儻:C=丂.iter().map(|c|九.亍[c]).sum();[C::from(丂.count()),儻,仿,0]}亇::佩{亮}=>{let
丂=j.丂(一);let d=书(j,丂);let 僊:C=九.乛.iter().map(|c|C::from(d[c]).min(亮)).sum();[C::from(丂.count()),-僊,仿,0]}亇::侨=>[C::from(j.丂(一).count()),储(j,一,&九.亚),仿,0,],亇::侴=>{let
丛=j.丛(一);let 也=C::from((丛&九.也).count());let 乸=C::from((丛&九.乸).count());match 丸.久{_=>[C::from(j.丂(一).count()),也,乸,仿],}}}}fn 佲(j:&I,丆:&[L])->I{let mut 丅=j.clone();丅.侑(丆);if
丅.丟().is_none(){丅.侑(&[]);}丅}fn 丆(j:&I,丮:&[丬],丞:丿)->K<L>{侠(j,&丮[F::from(丞.亍)%丮.len()],丞.什,)}fn 倇(j:&I,丮:&[丬],上:&[丿],乯:丿,乢:F,)->I{let mut 亡=j.clone();for
丐 in 0..乢{if 亡.丟().is_some(){break;}let 丞=上.get(丐).copied().unwrap_or(乯);亡=佲(&亡,&丆(&亡,丮,丞));}亡}fn 儞(j:&I,丮:&[丬],佶:O)->K<(丿,K<L>)>{let mut 丈:K<(丿,K<L>)>
=K::new();for 亍 in 0..丮.len().min(F::from(J::MAX)){for&什 in&倶{let 丞=丿{亍:亍 as J,什,};let c=丆(j,丮,丞);if!丈.iter().any(|(_,世)|*世==c){丈.push((丞,c));}}}丈}fn 傧(j:&I,丮:&[丬],乯:丿,乢:F,亀:F,亲:M<乙>,丸:&亽,)->K<丿>{let
丁=j.两();let 伡=||亲.is_some_and(|t|乙::now()>=t);let 九=仩::伟(j,丸);let 京=|上:&[丿]|仴(&倇(j,丮,上,乯,乢),丁,丸,九);let mut 下:(伴,K<丿>)=(京(&[]),K::new());let mut 乛:K<(I,K<丿>)>
=vec![(j.clone(),K::new())];for 傻 in 0..乢{let mut 亯:K<(伴,I,K<丿>)> =K::new();let mut 乒:HashMap<Z,F> =HashMap::new();for(俽,上)in&乛{if 伡(){break;}for(丞,c)in
儞(俽,丮,丸.佶){let 丅=佲(俽,&c);let mut 佻=上.clone();佻.push(丞);let v=仴(&丅,丁,丸,九);let 仴=侗(&丅,丁);match 乒.get(&仴){Some(&丵)if 亯[丵].0>=v=>{}Some(&丵)=>亯[丵]=(v,丅,佻),None=>{乒.insert(仴,亯.len());亯.push((v,丅,佻));}}}}if
亯.is_empty(){break;}亯.sort_by(|a,b|b.0 .cmp(&a.0));亯.truncate(亀);let 亵=傻+1==乢||伡();for(i,(_,_,上))in 亯.iter().take(if 亵{亀}else{1}).enumerate(){if i>0&&伡(){break;}let
v=京(上);if v>下.0{下=(v,上.clone());}}if 亵{break;}乛=亯.into_iter().map(|(_,s,p)|(s,p)).collect();}下.1}fn 上(j:&I,丮:&[丬],乯:丿,乢:F,僥:F,亲:M<乙>,丸:&亽,)->K<丿>{let 丁=j.两();let
九=仩::伟(j,丸);let 京=|上:&[丿]|仴(&倇(j,丮,上,乯,乢),丁,丸,九);let mut 下:(伴,K<丿>)=(京(&[]),K::new());let mut 亀=2;loop{let 乏=傧(j,丮,乯,乢,亀,亲,丸);let v=京(&乏);if v>下.0{下=(v,乏);}let
伡=亲.is_some_and(|t|乙::now()>=t);if 伡||(亲.is_none()&&亀>=僥){break;}亀*=2;}下.1}const 傉:Y=7;fn 倂(一:F,乹:O)->丬{丬{佘:J::MAX,亱:2,佊:18,伺:0,佞:乹&&一==1,佑:乹&&一==0,..丬::伹}}fn
倏(j:&I,丁:F,乹:O)->C{let mut j=j.clone();let 丷=倂(丁,乹);let 严=倂(1-丁,false);loop{if j.丟().is_some()||j.乁()>=傉||五(&j){break;}let 乜=if j.两()==丁{&丷}else{&严};let
丆=侠(&j,乜,乵::伊);j.侑(&丆);}let 丫=书(&j,j.丂(丁));let 世=书(&j,j.丂(1-丁));let mut 侏=0;for c in j.map().丕.iter(){match 丫[c].cmp(&世[c]){侦=>侏+=1,侥=>侏-=1,侤=>{}}}侏}fn
僩(j:&I,丁:F)->O{倏(j,丁,true)>=倏(j,丁,false)}const 偏:F=4+12;fn 乢(侇:impl BufRead,mut 体:impl Write,mut 佴:impl FnMut(&str,&str,Y,乙)->乞,)->Result<(),乞>{let mut
乂=侵{個:侇};let Some(first)=乂.为()?else{return Ok(());};let mut 仲=format!("{first}\n");乂.take(両(&first,"mine spot count")?,&mut 仲)?;let mut 丐=0;loop{let Some(first)=乂.为()?else{return
Ok(());};let 乗=乙::now();丐+=1;let mut 井=format!("{first}\n");乂.take(偏-1,&mut 井)?;for 乣 in["building count","unit count"]{let 为=乂.倍()?;let n=両(&为,乣)?;井.push_str(&为);井.push('\n');乂.take(n,&mut
井)?;}let 佴=佴(&仲,&井,丐,乗);writeln!(体,"{}",佴).and_then(|()|体.flush()).map_err(|付|format!("turn {}: cannot write the answer: {}",丐,付))?;}}struct 侵<R>{個:R,}impl<R:BufRead>侵<R>{fn
为(&mut self)->Result<M<乞>,乞>{let mut 为=乞::new();match self.個.read_line(&mut 为){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(为.trim_end_matches(['\r','\n']).to_string())),Err(付)=>Err(format!("cannot read input: {}",付)),}}fn
倍(&mut self)->Result<乞,乞>{self.为()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,井:&mut String)->Result<(),乞>{for
_ in 0..n{井.push_str(&self.倍()?);井.push('\n');}Ok(())}}fn 両(为:&str,乣:&str)->Result<F,乞>{match 为.trim().parse::<F>(){Ok(n)if n<=偣=>Ok(n),_=>Err(format!("bad {} {:?}",乣,为)),}}const
偣:F=144;const 傓:C=3;const 偘:C=2;const 偧:F=16;fn 僼(j:&I,丈:&mut Vec<L>){let 一=j.两();let mut 亠=侺{s:j.clone(),一,乆:1-一,丗:T[1-一],佉:T[一],丐:j.乁(),丈,};亠.伤();}struct
侺<'a>{s:I,一:F,乆:F,丗:F,佉:F,丐:Y,丈:&'a mut Vec<L>,}fn 佤(q:F)->(J,J){((q%U)as J,(q/U)as J)}fn 侍(丢:Y,q:F)->L{let(x,y)=佤(q);L::亖{丢,x,y}}fn 倧(七:J,q:F)->L{let(x,y)=佤(q);L::予{七,x,y}}impl
侺<'_>{fn 伤(&mut self){let l=self;if l.仄(){return;}l.亞();if l.仄(){return;}l.争();l.儱();}fn 乔(&self,与:F,乘:F)->C{C::from(self.s.map().乎(与,乘))}fn 义(&mut self,丒:L)->O{let
乫=self.s.义(丒);if 乫{self.丈.push(丒);}乫}fn 伃(&self,丳:&I)->O{丳.丟()==Some(乶::云(self.一))}fn 仄(&mut self)->O{let l=self;if l.s.丟().is_some(){return false;}for
q in l.s.亝().iter(){if l.乔(q,l.丗)!=1{continue;}let Some((丢,_))=l.s.从(q)else{continue;};let 丒=侍(丢,l.丗);let mut 丳=l.s.clone();if 丳.义(丒)&&l.伃(&丳){return l.义(丒);}}let
Some(乌)=l.傰()else{return false;};let mut 丳=l.s.clone();if!乌.iter().all(|&丒|丳.义(丒))||!l.伃(&丳){return false;}for 丒 in 乌{l.义(丒);}true}fn 傰(&self)->M<K<L>>{let
l=self;const 侰:C=C::MAX;let 亓=l.s.丶().亜();let 丰:K<G> =(1..=亓).map(|七|l.s.乚(l.一,七)).collect();let 优=|q:F|{丰.iter().position(|之|之.丌(q)).map(|万|(万 as J+1,10*(万
as C+1)))};let 丂=l.s.丂(l.一);let mut 三=[侰;P];let mut 乊=[F::MAX;P];let mut 乫=[false;P];for q in 丂.iter(){三[q]=0;}loop{let mut 丅:M<F> =None;for q in 0..P{if!乫[q]&&三[q]<侰&&丅.is_none_or(|n|三[q]<三[n]){丅=Some(q);}}let
Some(q)=丅 else{break;};if 三[q]>l.s.不(l.一){break;}乫[q]=true;if q==l.丗{break;}for&乥 in&l.s.map().专[0][q]{if 乥==亗{break;}let 乥=F::from(乥);if 乫[乥]||丂.丌(乥){continue;}let
Some((_,仈))=优(乥)else{continue;};if 三[q]+仈<三[乥]{三[乥]=三[q]+仈;乊[乥]=q;}}}if 三[l.丗]>l.s.不(l.一){return None;}let mut 乌=K::new();let mut q=l.丗;while!丂.丌(q){let(七,_)=优(q)?;乌.push(倧(七,q));q=乊[q];}乌.reverse();Some(乌)}fn
亩(&self,个:&I)->C{let(丁,仌)=(self.一,self.乆);let 乊=&self.s;let 両=|之:G|C::from(之.count());let 丏=両(个.丛(丁))-両(乊.丛(丁));let 佟=両(乊.丛(仌))-両(个.丛(仌));let 僢=両(乊.丂(仌))-両(个.丂(仌));let
佌=乊.仺(仌)-个.仺(仌);let 丩=両(乊.丩()&乊.丛(仌))-両(个.丩()&个.丛(仌));12*丏+20*佟+8*(僢-佟).max(0)+5*佌+25*丩}fn 倘(&self,q:F)->C{let l=self;let 么=l.s.map().丨.丌(q);if 么&&l.s.丶().伻()&&!l.s.丛(l.一).丌(q){20}else{0}}fn
俤(&self,丑:C)->O{let l=self;l.s.丄(l.乆).iter().any(|q|l.乔(q,l.佉)<=丑)}fn 亞(&mut self){let l=self;let mut 丄:K<(C,F)> =l.s.亝().iter().map(|q|(l.乔(q,l.丗),q)).collect();丄.sort_unstable();for(仃,q)in
丄{if l.s.丟().is_some(){return;}let Some((丢,七))=l.s.从(q)else{continue;};let 丰=l.s.乚(l.一,七);let 乥=l.s.map().专[l.一][q];let mut 下:M<(C,F)> =None;for&丅 in 乥.iter().take_while(|&&丅|丅!=亗){let
丅=F::from(丅);if!丰.丌(丅){continue;}let mut 丳=l.s.clone();if!丳.义(侍(丢,丅)){continue;}let 丘=if l.伃(&丳){100000}else{l.亩(&丳)+10*(仃-l.乔(丅,l.丗))+l.倘(丅)};if 下.is_none_or(|(乱,_)|丘>乱){下=Some((丘,丅));}}if
let Some((丘,丅))=下{if 丘>0{l.义(侍(丢,丅));}}}}fn 争(&mut self){let l=self;if l.s.丟().is_some(){return;}if l.俤(傓){l.儭();}else{l.丩();}}fn 儭(&mut self){let l=self;if!l.s.丶().伎()||l.s.不(l.一)<亢{return;}let
乥=l.s.map().专[l.一][l.佉];let 且:K<F> =乥.iter().take_while(|&&q|q!=亗).map(|&q|F::from(q)).collect();let 丷=l.s.丛(l.一);if 且.iter().any(|&q|丷.丌(q)&&l.s.乴().丌(q)){return;}for
q in 且{let(x,y)=佤(q);if l.义(L::亏{x,y}){return;}}}fn 丩(&mut self){let l=self;if!l.s.丶().伻(){return;}while l.s.不(l.一)>=亢{let 丼=l.s.map().丨&l.s.丛(l.一)&l.s.丂(l.一)&l.s.仗();let
Some(q)=丼.iter().min_by_key(|&q|(l.乔(q,l.佉),q))else{return;};let(x,y)=佤(q);if!l.义(L::亣{x,y}){return;}}}fn 儱(&mut self){let l=self;let 倎=if l.丐<=3{0}else{5};for
_ in 0..偧{if l.s.丟().is_some(){return;}let 不=l.s.不(l.一);if 不<10{return;}let 僘=l.俤(偘);let 乃=l.s.仜(l.一);let mut 下:M<(C,L)> =None;let mut 侙:M<(C,L)> =None;let
mut 俊=G::Q;for 七 in 1..=l.s.丶().亜(){let 丰=l.s.乚(l.一,七);let 亷=(乃&丰).东(俊);俊=丰;let 仈=10*C::from(七);if 仈>不{continue;}for q in 亷.iter(){let 丒=倧(七,q);let mut
丳=l.s.clone();if!丳.义(丒){continue;}let 乬=丳.不(l.一);let 丣=丳.丣(l.一);let 佌=l.s.仺(l.乆)-丳.仺(l.乆);let 傡=if 佌>0&&僘{乬+丣>=0}else{丣>=0&&(乬>=倎||佌>0)};if!傡{continue;}let
亩=l.亩(&丳);let 丘=亩+l.倘(q)-6*l.乔(q,l.丗)-10*(C::from(七)-1);if 亩>0{if 下.is_none_or(|(乱,_)|丘>乱){下=Some((丘,丒));}}else if 丣>=3&&乬>=倎+10&&七==1{if 侙.is_none_or(|(乱,_)|丘>乱){侙=Some((丘,丒));}}}}let
Some((_,丒))=下.or(侙)else{return;};if!l.义(丒){return;}}}}fn 僑(j:&I,丈:&mut Vec<L>){丈.clear();僼(j,丈);}const 乪:C=C::MAX;const 偦:F=8;struct 以{三:[C;P],乊:[J;P],}fn
佄(j:&I,一:F,亞:O,丗:F)->C{俚(j,一,了(j,一,亞),丗)}fn 俚(j:&I,一:F,了:G,丗:F)->C{let mut 三=乪;会(j,一,了,|丞,丽|{if 丽.丌(丗){三=10*丞 as C;}三!=乪});三}fn 俛(j:&I,一:F,了:G,丗:F,丑:C,)->C{let
mut 三=乪;会(j,一,了,|丞,丽|{if 10*丞 as C>丑{return true;}if 丽.丌(丗){三=10*丞 as C;}三!=乪});三}fn 儂(j:&I,一:F,了:G,丯:C,丗:F,丑:C,)->(G,C){let mut 五=G::Q;let mut 三=乪;会(j,一,了,|丞,丽|{let
丵=10*丞 as C;if 丵>丯&&(丵>丑||三!=乪){return true;}if 丵<=丯{五|=丽;}if 丵<=丑&&三==乪&&丽.丌(丗){三=丵;}三!=乪&&丵+10>丯});(五.东(j.丂(一)),三)}fn 傱(j:&I,一:F,亞:O,丗:F,丑:C,)->C{俛(j,一,了(j,一,亞),丗,丑)}fn
儃(j:&I,一:F,了:G,丯:C)->G{let mut 五=G::Q;会(j,一,了,|丞,丽|{if 10*丞 as C>丯{return true;}五|=丽;false});五.东(j.丂(一))}fn 傳(j:&I,一:F,了:G)->[C;P]{let mut 仕=[乪;P];会(j,一,了,|丞,丽|{for
q in 丽.iter(){仕[q]=10*丞 as C;}false});仕}fn 了(j:&I,一:F,亞:O)->G{if 亞&&一==j.两(){j.亝()}else{G::Q}}fn 会(j:&I,一:F,了:G,mut 佣:impl FnMut(F,G)->O,){let 亓=j.丶().亜();let
mut 优=[G::Q;3];let mut 乚=[G::Q;3];let mut 乒=G::Q;for 七 in 1..=亓{let 之=j.乚(一,七);乚[F::from(七)-1]=之;优[F::from(七)-1]=之.东(乒);乒|=之;}let mut 乄=[j.丂(一),G::Q,G::Q,G::Q];let
僫=了&j.丄(一);for 七 in 1..=亓{let 儧=僫&j.仡(七);乄[0]|=儧.专()&乚[F::from(七)-1];}let mut 乫=G::Q;for 丞 in 0..{let 丽=乄[丞%4].东(乫);乄[丞%4]=G::Q;if 佣(丞,丽){return;}乫|=丽;let
丅=丽.专().东(乫);for(傢,且)in 优.iter().enumerate(){乄[(丞+傢+1)%4]|=丅&*且;}if 乄.iter().all(|之|之.东(乫).is_empty()){break;}}}impl 以{fn 丽(j:&I,一:F,亞:O)->以{let 亓=F::from(j.丶().亜());let
mut 丰=[G::Q;3];for(万,之)in 丰.iter_mut().enumerate().take(亓){*之=j.乚(一,万 as J+1);}let 丂=j.丂(一);let 专=&j.map().专[0];let mut 三=[乪;P];let mut 乊=[亗;P];let mut
乄=[0u8;P];let mut 両=0;let mut 倔=G::Q;for q in 丂.iter(){三[q]=0;乄[両]=q as J;両+=1;}if 亞&&一==j.两(){for 与 in j.亝().iter(){let Some(七)=j.儵(与)else{continue;};let
主=G::q(与).专()&丰[F::from(七)-1];for q in 主.iter(){if 三[q]!=0{三[q]=0;乄[両]=q as J;両+=1;}}}}while 両>0{let mut 下=0;for 万 in 1..両{let(a,b)=(F::from(乄[万]),F::from(乄[下]));if(三[a],a)<(三[b],b){下=万;}}let
q=F::from(乄[下]);両-=1;乄[下]=乄[両];倔.丧(q);for&丅 in&专[q]{if 丅==亗{break;}let 丅=F::from(丅);if 倔.丌(丅)||丂.丌(丅){continue;}let Some(七)=丰[..亓].iter().position(|之|之.丌(丅))else{continue;};let
倦=三[q]+10*(七 as C+1);if 倦<三[丅]{if 三[丅]==乪{乄[両]=丅 as J;両+=1;}三[丅]=倦;乊[丅]=q as J;}}}以{三,乊}}fn path(&self,丗:F)->K<F>{let mut path=K::new();if 丗>=P||self.三[丗]==乪{return
path;}let mut q=丗;while self.乊[q]!=亗{path.push(q);q=F::from(self.乊[q]);}path.reverse();path}}struct 伱{丆:K<L>,三:C,}fn 僤(j:&I,一:F,q:F)->M<J>{(1..=j.丶().亜()).find(|&七|j.乚(一,七).丌(q))}fn
儇(乕:&mut I,丁:F,仂:F,丯:C,丆:&mut Vec<L>,乿:&mut i64,)->O{loop{if 乕.丟()==Some(乶::云(丁)){return true;}if 乕.丛(丁).丌(仂)&&乕.丂(丁).丌(仂){return true;}let 丱=以::丽(乕,丁,false);let
三=丱.三[仂];if 三==乪||*乿+三>丯{return false;}let Some(&q)=丱.path(仂).first()else{return false;};let Some(七)=僤(乕,丁,q)else{return false;};let 丒=L::予{七,x:(q%U)as
J,y:(q/U)as J,};if!乕.义(丒){return false;}*乿+=10*C::from(七);丆.push(丒);}}fn 俇(j:&I,丁:F,僐:&[F],丯:C)->M<伱>{let mut 乕=j.clone();let mut 丆=K::new();let mut 乿=0;for&仂
in 僐{if!儇(&mut 乕,丁,仂,丯,&mut 丆,&mut 乿){return None;}}(乿<=丯).then_some(伱{丆,三:乿,})}fn 儲(j:&I,丁:F,丗:F)->C{let 丕=j.map().丕;let 丛=j.丛(丁)&丕;let 佁=|mut 乀:G|loop{let
丅=乀|(乀.专()&丛);if 丅==乀{return 乀;}乀=丅;};let mut 乀=佁(j.丂(丁));let mut 主=0;while!乀.丌(丗){let 丽=乀.专().东(乀)&丕;if 丽.is_empty(){return C::MAX/20;}乀=佁(乀|丽);主+=1;}主}fn
佺(j:&I,丗:F,丯:C)->M<伱>{if 丯<0||j.丟().is_some()||丗>=P||j.map().乨.丌(丗){return None;}let 丁=j.两();if j.丛(丁).丌(丗)&&j.丂(丁).丌(丗){return Some(伱{丆:K::new(),三:0,});}if
10*儲(j,丁,丗)>丯{return None;}let mut 下=俇(j,丁,&[丗],丯);let first=以::丽(j,丁,false);let mut 乴:K<F> =(j.乴()&j.丛(1-丁)).iter().filter(|&乳|乳!=丗&&first.三[乳]!=乪).collect();乴.sort_by_key(|&乳|(j.map().乎(乳,丗),乳));乴.truncate(偦);for
乳 in 乴{if let Some(乌)=俇(j,丁,&[乳,丗],丯){if 下.as_ref().is_none_or(|乱|乌.三<乱.三){下=Some(乌);}}}下}const 健:F=20000;struct 伳{丆:K<L>,三:C,且:C,丄:C,争:C,丣:C,丝:C,}struct
佫{且:C,丄:C,争:C,}fn 俰(j:&I,一:F)->佫{let 丂=j.丂(一);let 丄=j.丄(一)&丂;let 丘=価(j,丄);佫{且:C::from(丂.count()),丄:丘,争:C::from(((j.丩()|j.乴())&丂).count()),}}struct 侼{丁:F,伅:G,乊:佫,丣:C,仹:F,丯:C,仼:F,path:K<L>,乏:K<伳>,index:HashMap<伉,F,BuildHasherDefault<DefaultHasher>>,}type
伉=[Z;3];fn 儽(mut 乼:伉,q:F)->伉{乼[q/64]|=1<<(q%64);乼}impl 侼{fn 信(&mut self,乕:&I,亵:M<F>,佟:伉,三:C,)->O{let l=self;let 丁=l.丁;let 亷=match 亵{None=>乕.仜(丁),Some(q)=>G::q(q).专(),}&l.伅;let
亷=亷.东(乕.丛(丁));let mut 丰=[G::Q;3];for 七 in 1..=乕.丶().亜(){丰[F::from(七)-1]=乕.乚(丁,七);}for q in 亷.iter(){let 亓=F::from(乕.丶().亜());let Some(万)=丰[..亓].iter().position(|之|之.丌(q))else{continue;};let
七=万 as J+1;let 仈=10*C::from(七);if 三+仈>l.丯{continue;}if l.仼>=健{return false;}l.仼+=1;let mut 丅=乕.clone();let 丒=L::予{七,x:(q%U)as J,y:(q/U)as J,};if!丅.义(丒){continue;}l.path.push(丒);let
丧=儽(佟,q);l.億(&丅,丧,三+仈);let 傺=l.path.len()<l.仹&&丅.丟().is_none();let 僎=!傺||l.信(&丅,Some(q),丧,三+仈);l.path.pop();if!僎{return false;}}true}fn 億(&mut self,个:&I,丧:伉,三:C){let
l=self;let 传=1-l.丁;let 乽=俰(个,传);let 且=l.乊.且-乽.且;let 丄=l.乊.丄-乽.丄;if 且<=0&&丄<=0{return;}let 争=l.乊.争-乽.争;let 丣=个.丣(l.丁)-l.丣;let 允=个.丟()==Some(乶::云(l.丁));let
丝=if 允{C::MAX/2}else{3*且+丄+10*争+2*丣-三};if let Some(&丵)=l.index.get(&丧){if 三>=l.乏[丵].三{return;}}let 临=伳{丆:l.path.clone(),三,且,丄,争,丣,丝,};match l.index.get(&丧){Some(&丵)=>l.乏[丵]=临,None=>{l.index.insert(丧,l.乏.len());l.乏.push(临);}}}}fn
俟(j:&I,仹:F,丯:C,丑:F)->K<伳>{串(j,仹,丯,丑).0}fn 串(j:&I,仹:F,丯:C,丑:F)->(K<伳>,F){if j.丟().is_some()||仹==0||丑==0{return(K::new(),0);}let 丁=j.两();let 传=1-丁;let mut
伤=侼{丁,伅:j.丛(传)|j.丛(传).专(),乊:俰(j,传),丣:j.丣(丁),仹,丯,仼:0,path:K::new(),乏:K::new(),index:HashMap::default(),};伤.信(j,None,[0;3],0);let 仼=伤.仼;let mut 乏=伤.乏;乏.sort_by(|a,b|b.丝.cmp(&a.丝).then(a.三.cmp(&b.三)));乏.truncate(丑);(乏,仼)}const
仔:C=1000000;const 佭:C=200;fn 侘(j:&I,一:F)->[C;5]{let 丂=j.丂(一);let 丄=価(j,j.丄(一)&丂);[j.不(一),3*j.丣(一),4*C::from(丂.count()),丄,10*C::from((j.乴()&丂).count()),]}fn
価(j:&I,且:G)->C{(1..=3u8).map(|七|{10*C::from(七)*C::from((且&j.仡(七)).count())}).sum()}fn 买(j:&I,一:F)->C{侘(j,一).iter().sum()}fn 俸(j:&I,一:F,乭:G)->C{let 丑=j.不(一)+j.丣(一)+佭;俩(j,一,俛(j,一,乭,T[1-一],丑),)}fn
俷(j:&I,一:F,乭:G)->(C,G){let 丯=j.不(一)+j.丣(一);let(丱,三)=儂(j,一,乭,丯,T[1-一],丯+佭,);(俩(j,一,三),丱)}fn 俩(j:&I,一:F,三:C)->C{if 三==乪{return C::MIN;}j.不(一)+j.丣(一)-三}fn
何(仸:C)->C{仸.clamp(-佭,0)}fn 僆(j:&I,一:F,乭:[G;2],)->(C,[C;2]){let 世=1-一;俥(j,一,||{[俸(j,一,乭[0]),俸(j,世,乭[1]),]})}fn 俥(j:&I,一:F,亪:impl FnOnce()->[C;2],)->(C,[C;2]){let
世=1-一;match j.丟(){Some(乶::云(儼))=>{return(if 儼==一{仔}else{-仔},[0,0])}Some(乶::侯)=>return(0,[0,0]),None=>{}}let mut 丝=买(j,一)-买(j,世);if 一==j.两(){let mut 丅=j.clone();丅.伖();if
丅.丟().is_none()&&傱(&丅,世,true,T[一],丅.不(世))!=乪{丝-=仔/2;}}let 亪=亪();(丝+何(亪[0])-何(亪[1]),亪)}
