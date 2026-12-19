// Bundled by cg-bundler from the `ice-and-fire-bot-plan` package. Minified (ADR 0045).
type F=usize;type J=u8;type 佁=u16;type Z=u32;type P=u64;type 优=u128;type 亽=i32;type C=i64;type 乷=f64;type M=bool;type 乥=String;type 九=Instant;type K<T>=Vec<T>;type
O<T>=Option<T>;use std::cell::RefCell as 仵;use std::cmp::Ordering::Equal as 俉;use std::cmp::Ordering::Greater as 俊;use std::cmp::Ordering::Less as 俋;use
std::cmp::Reverse as 伙;use std::env::var as 冘;use std::sync::OnceLock as 写;use std::cell::RefCell;use std::collections::{BTreeMap,HashMap};use std::hash::BuildHasherDefault;use
std::io::{self,BufRead,Write};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const
傖:M=true;fn 儢(j:&I,q:F,似:C,丵:G,乔:C)->M{let 丂=j.両();let 乇=1-丂;let 倧=傖&&乔<=j.上(乇)+2*j.丣(乇).max(0);let 众=G::q(q)|G::q(q).且();if!倧&&(众&丵).is_empty(){return
false;}let(x,y)=亖(q);let mut 中=j.clone();if!中.乓(L::亗{x,y}){return false;}if 係(&中,丂)<似{return true;}倧&&佛(&中,乇,false,U[丂])>乔}const 傿:J=2;const 僐:J=1;const
傅:J=2;const 偼:M=false;fn 偗(j:&I,乇:F)->[C;Q]{僿(j,乇,乸(j,乇))}fn 倌(丩:G,仩:&[C;Q])->G{let 仇=丩.iter().map(|q|仩[q]).max();let mut 丑=G::T;for q in 丩.iter(){if Some(仩[q])==仇{丑.並(q);}}丑}fn
億(j:&I,丂:F,儴:G,q:F)->M{let 伱=!j.丘(丂).丈(q)&&!j.丘(1-丂).丈(q);伱&&(G::q(q).且()&儴.专(j.丘(丂))).is_empty()}const 傧:F=4;const 俐:F=5;#[derive(Clone)]enum 乀{仸(L),仏(K<L>),}impl
乀{fn 丆(&self)->&[L]{match self{乀::仸(丗)=>std::slice::from_ref(丗),乀::仏(丆)=>丆,}}}fn 亖(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 倞(j:&I,万:&mut Vec<乀>){万.clear();if
j.丝().is_some(){return;}let 丂=j.両();let 乾=j.串().亪();let mut 乃=[G::T;4];let 伤=j.佞(丂);for 七 in 1..=乾{乃[F::from(七)]=伤[F::from(七)-1];}for 丒 in j.亞().iter(){let
Some((严,七))=j.仠(丒)else{continue;};let 丟=G::q(丒).且()&乃[F::from(七)];for 乜 in 丟.iter(){let(x,y)=亖(乜);万.push(乀::仸(L::亢{严,x,y}));}}let 上=j.上(丂);let 丁=j.丁(丂);let
丬=j.估(丂);let 冃=match 傿{0=>丬,1=>{let 伢=j.map().世.专(丁).且()&丁;丬.专(丁)|伢}_=>丬.专(丁),};for 七 in 1..=乾{let 下=10*C::from(七);if 上<下{break;}let mut 丛=冃&乃[F::from(七)];for
儶 in 1..七{丛=丛.专(乃[F::from(儶)]);}let 兮=偼&&七==1&&j.乄()>=佋;for q in 丛.iter(){if 兮&&億(j,丂,乃[1],q){continue;}let(x,y)=亖(q);万.push(乀::仸(L::亐{七,x,y}));}}if 上>=亰{let
举=j.丘(丂)&丬&j.仕();if j.串().佑(){let mut 丩=举&j.map().丩;if 丩.count()>=2{丩=倌(丩,&偗(j,1-丂));}for q in 丩.iter(){let(x,y)=亖(q);万.push(乀::仸(L::亱{x,y}));}}if j.串().伟(){let
伢=j.map().世.专(j.丘(丂)).且();let 丛=(举&伢).专(j.map().丩);let 丵=丵(j,1-丂);let 似=C::from((丵&j.丁(丂)).count());let 乔=佛(j,1-丂,false,U[丂]);let 乏={G::T};for q in 丛.iter().filter(|&q|{let
众=G::q(q)|G::q(q).且();!(众&乏).is_empty()||儢(j,q,似,丵,乔)}){let(x,y)=亖(q);万.push(乀::仸(L::亗{x,y}));}}}let 儡=match 僐{1=>亰,2=>10,_=>C::MAX,};if 上>=儡{let 丵=丵(j,1-丂);let
伱=j.map().世.专(j.丘(丂)|j.丘(1-丂));for 丒 in(j.亞()&丵).iter(){let Some((严,七))=j.仠(丒)else{continue;};let 丟=G::q(丒).且()&乃[F::from(七)]&伱;let(侣,侤)=亖(丒);let 伅={if
j.map().丩.丈(丒){continue;}L::亗{x:侣,y:侤}};for 乜 in 丟.iter(){let(x,y)=亖(乜);万.push(乀::仏(vec![L::亢{严,x,y},伅]));}}}if 上>=亰&&j.串().伟(){儕(j,&乃,万);}for 丫 in 倏(j,俐,上,傧){if
丫.丆.len()>1{万.push(乀::仏(丫.丆));}}if let Some(乔)=侙(j,U[1-丂],上){if 乔.丆.len()>1{万.push(乀::仏(乔.丆));}}}fn 儕(j:&I,乃:&[G;4],万:&mut Vec<乀>){let 丂=j.両();let 乇=1-丂;let
丵=丵(j,乇);let 丳=j.丘(丂);let 丠=j.丘(乇);let 伢=丠.且();let 丩=j.map().丩;for 丒 in(j.亞()&丵&j.丁(丂)).iter(){if 丩.丈(丒){continue;}let Some((严,七))=j.仠(丒)else{continue;};let
僭=j.map().乖(丒,U[乇]);let 丟=G::q(丒).且()&乃[F::from(七)];let(侣,侤)=亖(丒);for 乜 in 丟.iter(){let 侓=match 傅{1=>丳.丈(乜)&&j.map().乖(乜,U[乇])>僭,2=>丳.丈(乜)&&伢.丈(乜),_=>丳.丈(乜)||(丠.丈(乜)&&乜!=U[乇]),};if!侓{continue;}let(x,y)=亖(乜);万.push(乀::仏(vec![L::亢{严,x,y},L::亗{x:侣,y:侤},]));}}}const
俩:F=1<<10;const 侎:F=40;type 傄=([P;侎],K<件>);thread_local!{static 俏:RefCell<K<O<傄>>> =RefCell::new(vec![None;俩]);}fn 倏(j:&I,亩:F,个:C,丏:F)->K<件>{let(亸,hash)=亸(j,亩,个,丏);let
亃=(hash as F)&(俩-1);let 仭=俏.with(|c|match&c.borrow()[亃]{Some((k,丯))if*k==亸=>Some(丯.clone()),_=>None,});if let Some(丯)=仭{return 丯;}let 丯=儀(j,亩,个,丏);俏.with(|c|c.borrow_mut()[亃]=Some((亸,丯.clone())));丯}fn
亸(j:&I,亩:F,个:C,丏:F)->([P;侎],P){let 丂=j.両();let 亹=1-丂;let 停=j.丅(丂).专(j.丁(丂));let 亥=j.丅(亹)|停;let mut k=[0u64;侎];let mut i=0;let mut 乡=|b:G|{k[i..i+3].copy_from_slice(&b.亼());i+=3;};乡(j.丘(亹));乡(j.丁(亹));乡(j.丅(亹));for
七 in 1..=3u8{乡(j.仢(七)&亥);}乡(j.丧());乡(j.乣());乡(j.丘(丂));乡(j.丁(丂));乡(停);乡(j.map().世);k[36]=j.上(丂)as P;k[37]=j.丣(丂)as P;k[38]=个 as P;let 丝=match j.丝(){None=>0,Some(乞::但)=>1,Some(乞::亊(伿))=>2+伿
as P,};k[39]=丂 as P|(j.串()as P)<<2|丝<<8|(亩 as P)<<16|(丏 as P)<<32;let mut h:P=0;for w in k{h=(h.rotate_left(5)^w).wrapping_mul(0x517cc1b727220a95);}(k,h^(h>>29))}const
佋:Z=8;const 俢:J=2;const 僜:C=6;fn 乸(j:&I,一:F)->G{侰(j,一,俢)}fn 侰(j:&I,一:F,丒:J)->G{let mut 乸=G::T;if 丒>3{return 乸;}for 七 in 丒.max(1)..=3{乸|=j.仢(七);}乸&j.丅(一)&j.丁(一)}fn
丵(j:&I,乴:F)->G{let 个=j.上(乴)+j.丣(乴);兗(j,乴,乸(j,乴),个)}fn 们(j:&I,一:F)->G{丵(j,1-一)&j.丁(一)}fn 係(j:&I,一:F)->C{C::from(们(j,一).count())}const 信:C=3;fn 儻(丛:C)->C{丛/信}const
傲:C=60;fn 丧(j:&I,一:F,们:G)->C{let 丁=j.丁(一);let 仨=j.丧()&丁;let safe=C::from(仨.专(们).count());let 乏=C::from((仨&们).count());let 丛=C::from(丁.count());let 俹=if
j.乄()<=傁{丛/傀+偿}else{儻(丛)};俹*safe+俹*傲*乏/100}fn 偠(j:&I,一:F)->C{{return 0;}}const 傁:Z=15;const 偿:C=4;const 傀:C=信;const 僋:C=2;const 僌:J=2;fn 偪(j:&I,一:F)->C{let
丁=j.丁(一);let 乇={j.丁(1-一)};let 三=偓(丁,乇,一,修);let 仭=俭.with(|互|{let 亃=&互.borrow()[三];(亃.0==丁&&亃.1==乇&&亃.2==一 as J+1).then_some(亃.3)});if let Some(丐)=仭{return
丐;}let 丐={冏(j,一,丁,乇)};俭.with(|互|互.borrow_mut()[三]=(丁,乇,一 as J+1,丐));丐}fn 偓(丁:G,业:G,一:F,兪:F)->F{let[a,b,c]=丁.亼();let[e,f,g]=业.亼();let mut hash=(a^b.rotate_left(21)^c.rotate_left(42)^(e^f.rotate_left(13)^g.rotate_left(37)).wrapping_mul(0x2545f4914f6cdd1d)^一
as P).wrapping_mul(0x9e3779b97f4a7c15);hash^=hash>>29;(hash as F)&(兪-1)}fn 冏(j:&I,一:F,丁:G,乇:G)->C{let 乆=U[一];if!丁.丈(乆){return 0;}let 丫=侴(丁).专(G::q(乆));if
丫.is_empty(){return 0;}let 世=j.map().世;let mut 丬=乇&世;for _ in 0..僌{丬=(丬|丬.且())&世;}let 乳=丫&丬;if 乳.is_empty(){return 0;}let 三=偓(丁,乳,一,保);let 仭=俜.with(|互|{let
亃=&互.borrow()[三];(亃.0==丁&&亃.1==乳&&亃.2==一 as J+1).then_some(亃.3)});if let Some(丐)=仭{return 丐;}let 丐=偫(丁,乆,乳);debug_assert_eq!(丐,冐(丁,乆,丬));俜.with(|互|互.borrow_mut()[三]=(丁,乳,一
as J+1,丐));丐}const 修:F=1<<15;const 保:F=1<<12;thread_local!{static 俭:仵<K<(G,G,J,C)>> =仵::new(vec![(G::T,G::T,0,0);修]);static 俜:仵<K<(G,G,J,C)>> =仵::new(vec![(G::T,G::T,0,0);保]);}fn
侴(丁:G)->G{let n=丁.佴();let s=丁.併();let e=丁.偐();let w=丁.偑();let 兀=e.佴();let 元=w.佴();let 兢=e.併();let 具=w.併();let 儫=[n&兀&e,e&兢&s,s&具&w,w&元&n];let 仍=|a:G,b:G|(a|b).专(a&b);let
俲=|[a,b,c,d]:[G;4]|{let(偊,俼)=(仍(a,b),a&b);let(偋,俾)=(仍(c,d),c&d);let t=偊&偋;let 俽=仍(俼,俾);(仍(偊,偋),仍(俽,t),(俼&俾)|(t&俽))};let(儣,倢,儤)=俲([n,e,s,w]);let(儊,倓,儋)=俲(儫);let
俶=儊.专(儣);let 偰=仍(倢,倓);let 儁=仍(偰,俶);let 僮=倓.专(倢)|俶.专(偰);let 儂=仍(仍(儤,儋),僮);丁&(儁|儂)}fn 冐(丁:G,乆:F,丬:G)->C{if!丁.丈(乆){return 0;}let 丸=(侴(丁)&丬).专(G::q(乆));let
丐=偫(丁,乆,丸);debug_assert_eq!(丐,冑(丁,乆,丬));丐}fn 偫(丁:G,乆:F,mut 丸:G)->C{if!丁.丈(乆){return 0;}let 乬=丁.count();let mut 乳=0i64;let mut 仇=0i64;let mut 俱=|丶:G|{let
丫=C::from(乬-1-丶.count());if 丫>0{乳+=4;仇=仇.max(4*丫);}};let mut 丽=G::q(乆);while!丸.is_empty(){let 产=(丽.且()&丁).专(丽);if 产.is_empty(){for _ in 丸.iter(){俱(丽);}break;}for
v in(产&丸).iter(){let 乫=丁.专(G::q(v));let mut 丶=丽;loop{let 丄=(丶|丶.且())&乫;if 丄==丶{break;}丶=丄;}俱(丶);}丸=丸.专(产);丽|=产;}(乳+仇)/4}fn 冑(丁:G,乆:F,丬:G)->C{if!丁.丈(乆){return
0;}let 乬=丁.count();let mut 乳=0i64;let mut 仇=0i64;for v in(侴(丁)&丬).iter(){if v==乆{continue;}let 乫=丁.专(G::q(v));let mut 丶=G::q(乆);loop{let 丄=(丶|丶.且())&乫;if
丄==丶{break;}丶=丄;}let 丫=C::from(乬-1-丶.count());if 丫>0{乳+=4;仇=仇.max(4*丫);}}(乳+仇)/4}fn 兦(j:&I,一:F)->C{僋*(偪(j,1-一)-偪(j,一))}fn 倐(j:&I,一:F)->C{if j.上(一)+j.丣(一)>=0{return
0;}偧(j,j.丅(一)&j.丁(一))}const 傦:C=15;const 僤:[C;2]=[3,1];const 僢:[C;2]=[4,20];fn 倷(j:&I,一:F)->[C;3]{侬(j,j.丅(一)&j.丁(一))}fn 偟([_,偦,俄]:[C;3])->C{let 俷=|七:F|(3-僤[七])*僢[七];-傦*偦+俷(0)*偦+俷(1)*俄}const
傕:C=0;const 傘:C=3;const 傗:C=100;fn 偘(伍:C)->C{if 伍<0{return 0;}傕+傘*伍.min(傗)/2}const 侉:J=2;const 俛:C=1;const 俚:C=3;const 傚:J=3;fn 仅(j:&I,一:F)->C{let 世=j.map().世;let
mut 丅=G::T;for 七 in 1..=傚.min(3){丅|=j.仢(七);}let 丅=丅&j.丅(一)&j.丁(一);if 丅.is_empty(){return 0;}let mut 仌=世.专(j.丘(一));let mut 亥=G::T;let mut 丟=0;for 乖 in 1..=俚{仌=(仌|仌.且())&世;let
亷=(丅&仌).专(亥);丟+=(乖-1)*C::from(亷.count());亥|=亷;if 亥==丅{return 俛*丟;}}丟+=俚*C::from(丅.专(亥).count());俛*丟}const 僗:C=1;const 僔:Z=7;const 僓:C=2;const 僕:M=false;const
僖:C=0;fn 佸(j:&I,一:F)->C{其(j,一,(僗,僔,僓,僕,僖),)}fn 其(j:&I,一:F,(东,丒,什,伅,倻):(C,Z,C,M,C),)->C{if 东==0||j.乄()<丒{return 0;}let 世=j.map().世;let mut 丅=j.丅(一)&j.丁(一)&j.仢(1);if
伅{let mut 丬=j.丅(1-一);for _ in 0..2{丬=(丬|丬.且())&世;}丅=丅.专(丬);}if 丅==G::T{return 0;}let 偣=j.亂(一,1).专(j.丘(一));let 兝=j.丘(一)|偣;let mut 仌=偣;let mut 亥=G::T;let
mut 丟=0;let mut 值=0;for 乖 in 1..什{仌=(仌|仌.且())&兝;let 亷=(丅&仌).专(亥);丟+=(乖-1)*C::from(亷.count());if 乖==1&&倻!=0&&一==j.両(){值=C::from((亷&j.亞()).count());}亥|=亷;if
亥==丅{break;}}丟+=(什-1)*C::from(丅.专(亥).count());东*丟+倻*值}fn 仃(j:&I,一:F)->C{{return 0;}}fn 倍(j:&I,一:F)->C{{return 0;}}fn 偖(j:&I,一:F,们:G)->C{{return 0;}}const
傞:C=4;const 傟:C=4;fn 倸(j:&I,乽:[C;3])->C{if j.乄()<佋{return 0;}免(乽)}fn 免([光,_,_]:[C;3])->C{傟*(光-傞).max(0)}const 僥:C=8;fn 也(j:&I,一:F)->(G,G){let 丁=j.丁(一);let
亦=丁&j.丘(1-一).且();let 乣=j.乣()&丁;(亦,亦&(乣|乣.且()))}fn 偩(j:&I,一:F)->C{if(j.乣()&j.丁(一)).is_empty(){return 0;}僥*C::from(也(j,一).1 .count())}const 傋:C=4;const 傊:C=0;const
傌:Z=14;const 傉:C=2;fn 仴(j:&I,一:F)->C{{return 0;}}struct 俙{世:G,乼:G,书:G,}thread_local!{static 傍:仵<O<俙>> =const{仵::new(None)};}fn 儝(j:&I)->(G,G){傍.with(|q|{let
mut 乤=q.borrow_mut();let 世=j.map().世;if 乤.as_ref().is_none_or(|z|z.世!=世){let 仲=仲(j);let mut 乼=G::T;for c in 世.iter(){if 仲[c]<=傉{乼.並(c);}}*乤=Some(俙{世,乼,书:佪(j),});}乤.as_ref().map_or((G::T,G::T),|z|(z.乼,z.书))})}fn
亓(j:&I,一:F)->C{if j.乄()>傌{return 0;}let(乼,书)=儝(j);let mut 乬=0;let 丱=|乱:G|C::from(乱.count());let(丼,丠)=(j.丁(一),j.丁(1-一));乬+=傋*(丱(丼&乼)-丱(丠&乼));乬+=傊*(丱(丼&书)-丱(丠&书));乬}fn
儙(j:&I,一:F)->C{{return 0;}}const 傡:C=20;const 傢:O<Z> =Some(45);const 傠:O<Z> =Some(30);fn 倜(j:&I,一:F)->C{let 俄=j.丅(一)&j.丁(一)&j.仢(3);C::from((俄&j.丁(1-一).且()).count())}fn
儭(j:&I,一:F)->C{let 举=j.map().世.专(j.丘(0)|j.丘(1)).count();let 乏=|儛:O<Z>|儛.is_some_and(|僬|举<=僬);let mut 仯=0;if 乏(傢){仯+=倜(j,一);}if 乏(傠){仯-=倜(j,1-一);}傡*仯}const
佌:F=17;const 僦:O<C> =Some(1000);const 俯:[C;佌]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const 俥:(Z,Z)=(5,15);const 俦:[C;佌]=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100,];const
僁:M={let mut i=0;let mut 倒=false;while i<佌{倒|=俦[i]!=俯[i];i+=1;}倒};fn 五(佻:C,令:C)->C{if 令==100{佻}else{佻*令/100}}fn 儎(j:&I,一:F)->C{let(亸,hash)=儏(j,一);let 亃=(hash
as F)&(俖-1);let 仭=俕.with(|互|{let 互=互.borrow();let(k,v)=&互[亃];(*k==亸).then_some(*v)});if let Some(丐)=仭{return 丐;}let 与=j.乄();let 亅=if 僁&&(俥.0..=俥.1).contains(&与){&俦}else{&俯};let
丐=儐(j,一,亅);俕.with(|互|互.borrow_mut()[亃]=(亸,丐));丐}const 俖:F=1<<12;const 佇:F=45;thread_local!{static 俕:仵<K<([P;佇],C)>> =仵::new(vec![([P::MAX;佇],0);俖]);}fn
儏(j:&I,一:F)->([P;佇],P){let mut k=[0u64;佇];let mut i=0;let mut 乡=|b:G|{k[i..i+3].copy_from_slice(&b.亼());i+=3;};for s in 0..2{乡(j.丘(s));乡(j.丁(s));乡(j.丅(s));}for
七 in 1..=3u8{乡(j.仢(七));}乡(j.丧());乡(j.乣());乡(j.亞());乡(j.map().世);乡(j.map().丩);k[39]=j.上(0)as P;k[40]=j.上(1)as P;k[41]=j.丣(0)as P;k[42]=j.丣(1)as P;k[43]=(一
as P)|(j.両()as P)<<2|(j.串()as P)<<4|P::from(j.乄())<<8;let 丝=match j.丝(){None=>0,Some(乞::但)=>1,Some(乞::亊(伿))=>2+伿 as P,};k[44]=丝;let mut h:P=0;for&i in&傒{h=h.wrapping_add(k[i].wrapping_mul((2*i
as P+1).wrapping_mul(0x9e3779b97f4a7c15)),);}h=(h^(h>>31)).wrapping_mul(0x517cc1b727220a95);(k,h^(h>>29))}const 傒:[F;29]=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,27,28,29,30,31,32,39,40,41,42,43,];#[inline(always)]fn
儐(j:&I,一:F,w:&[C;佌])->C{let 乸=[侰(j,一,侉),侰(j,1-一,侉),];let 倝=俢==侉;let mut 侷=[G::T;2];let 乽=[倷(j,一),倷(j,1-一)];let 仚=[侻(j,一,乽[0]),侻(j,1-一,乽[1]),];let(丙,亝)=if
倝{倗(j,一,&仚,||{let(丳,克)=倮(j,一,乸[0]);let(丠,兺)=倮(j,1-一,乸[1]);侷=[克,兺];[丳,丠]})}else{儒(j,一,乸)};let 偙=偘(亝[0])-偘(亝[1]);if j.丝().is_some(){return 丙+偙;}let 丙=match
僦{Some(偀)if 僼(j,j.両())=>{let 丙=if 一==j.両()&&丙<=-亿/4{丙+亿/2}else{丙};if 一==j.両(){丙+偀}else{丙-偀}}_=>丙,};let mut 丙=丙+五(偙,w[6]);if w[..6].iter().any(|&x|x!=100){for(i,&令)in
w.iter().enumerate().take(5){let 佯=仚[0][i]-仚[1][i];丙+=五(佯,令)-佯;}let 偁=佰(亝[0])-佰(亝[1]);丙+=五(偁,w[5])-偁;}let(丳,丠)=if 倝{(侷[1]&j.丁(一),侷[0]&j.丁(1-一),)}else{(们(j,一),们(j,1-一))};let
似=C::from(丠.count())-C::from(丳.count());丙-佸(j,一)+佸(j,1-一)-仃(j,一)+仃(j,1-一)-倍(j,一)+倍(j,1-一)-倸(j,乽[0])+倸(j,乽[1])-偠(j,一)+偠(j,1-一)+偖(j,一,丳)-偖(j,1-一,丠)+五(-2*倐(j,一)+2*倐(j,1-一),w[7])+五(兦(j,一),w[8])+五(偟(乽[0])-偟(乽[1]),w[9],)+五(-仅(j,一)+仅(j,1-一),w[10])+五(僜*似/4,w[11])+五(丧(j,一,丳)-丧(j,1-一,丠),w[12],)+五(偩(j,一)-偩(j,1
-一),w[13])+五(亓(j,一),w[14])+五(仴(j,一),w[15])+五(儙(j,一),w[16])+儭(j,一)}const 傱:Z=16;const 傜:J=0;const 傂:J=0;const 傃:Z=20;const 僎:J=0;fn 倘(与:Z)->M{(佋..=傃).contains(&与)}fn
儩(与:Z)->M{(佋..=傱).contains(&与)}fn 兟(j:&I)->G{let 丂=j.両();(j.丁(丂)&j.仕()&j.map().丩).专(丵(j,1-丂))}fn 僾(j:&I)->O<F>{let 丩=兟(j);if 丩.is_empty(){return None;}let
仩=偗(j,1-j.両());倌(丩,&仩).iter().next()}fn 兯(j:&I)->(I,K<L>){let mut 中=j.clone();let mut 丧=K::new();{return(中,丧);}}fn 優(j:&I)->(I,K<L>){let mut 中=j.clone();let
mut 丧=K::new();{return(中,丧);}}fn 兣(j:&I)->(I,K<L>){{return(j.clone(),K::new());}}fn 佒(j:&I,丆:&[L])->O<I>{let mut 丄=j.clone();丆.iter().all(|&c|丄.乓(c)).then_some(丄)}fn
冁(j:&I,丌:&[L])->K<L>{let 丂=j.両();let mut 丌=丌.to_vec();for i in 0..丌.len(){if!matches!(丌[i],L::亗{..}){continue;}let mut 偮=丌.clone();偮.remove(i);let(Some(偭),Some(偯))=(佒(j,&丌),佒(j,&偮))else{continue;};if
係(&偯,丂)>係(&偭,丂)||佛(&偯,1-丂,false,U[丂])<佛(&偭,1-丂,false,U[丂]){continue;}let Some(乑)=佒(j,&丌[..i]).and_then(|丮|僾(&丮))else{continue;};let(x,y)=亖(乑);let mut 主=丌.clone();主[i]=L::亱{x,y};if
佒(j,&主).is_some(){丌=主;}}丌}struct 僚{冞:僡,丅:K<(Z,F,[J;傝])>,}const 佂:F=1;const 僅:F=0;const 俓:O<F> =None;const 偽:乷=2000.0;#[derive(Clone,Copy,PartialEq)]enum
争{仼,佅,俘,}#[derive(Clone,Copy)]struct 佉{井:Z,事:F,仛:F,仮:争,举:M,}const 傴:乷=1000.0;const 傈:优=50;const 傥:乷=4000.0;const 傤:O<佉> =Some(佉{井:100,事:2,仛:2,仮:争::仼,举:true,});const
傶:O<(C,F)> =Some((15,99));const 傯:F=8*佂;const 僄:F=3*佂;const 储:F=32*佂;const 僆:P=300*佂 as P;const 偻:乷=0.75;const 傑:O<Z> =Some(6);const 傏:M=false;const 傎:C=10;const
傐:Z=6;#[derive(Clone,Copy)]struct 乘{乛:O<九>,临:O<九>,乕:O<九>,亍:P,}#[derive(Default)]struct 位{丆:K<L>,侜:F,亳:P,丞:F,两:F,倂:F,亴:F,丙:O<C>,么:M,偝:M,伷:F,}#[derive(Clone)]struct
乻{丆:K<L>,伦:C,}struct 亣{丆:K<L>,丢:I,first:O<P>,不:O<K<乻>>,}type 价=HashMap<P,C,BuildHasherDefault<來>>;struct 仺{丂:F,乌:M,丏:乘,亳:P,伆:价,仜:O<K<乀>>,佷:M,乗:O<会>,企:(F,F),今:K<(F,C)>,}const
僒:C=0;const 僂:C=25;const 偶:M=true;const 偵:M=false;const 側:O<J> =None;fn 今(j:&I,丂:F)->K<(F,C)>{j.丅(1-丂).iter().filter_map(|q|{j.仠(q).map(|(_,七)|(q,10*C::from(七)))}).collect()}fn
党(今:&[(F,C)],丢:&I,丂:F)->C{let(丳,丠)=(丢.丘(丂),丢.丁(1-丂));今.iter().filter(|&&(q,_)|丳.丈(q)||!丠.丈(q)).map(|&(_,下)|下).sum()}fn 僳(j:&I,丞:&[乻],万:&mut Vec<乀>){let
仛=丞.iter().map(|乎|乎.丆.as_slice());僴(j,仛,(偶,偵,側),万,);}fn 僴<'a>(j:&I,仛:impl Iterator<Item=&'a[L]>,(乣,且,七):(M,M,O<J>),万:&mut Vec<乀>,){let 丂=j.両();let 丼=j.丁(丂);let
mut 伪=G::T;for 乎 in 仛{for 丗 in 乎{if let L::亐{x,y,..}|L::亢{x,y,..}=*丗{let q=F::from(y)*Y+F::from(x);if 丼.丈(q){伪|=G::q(q);}}}}if 伪.is_empty(){return;}let
举=j.仕()&丼;let 上=j.上(丂);let 偂=|丗:L,万:&mut Vec<乀>|{if!万.iter().any(|a|a.丆()==[丗]){万.push(乀::仸(丗));}};if 乣&&上>=亰&&j.串().伟(){let mut 丛=伪;if 且{丛|=伪.且();}for
q in(丛&举).专(j.map().丩).iter(){let(x,y)=亖(q);偂(L::亗{x,y},万);}}if let Some(七)=七.filter(|&七|七<=j.串().亪()){if 上>=10*C::from(七){for q in(伪&举).iter(){let(x,y)=亖(q);偂(L::亐{七,x,y},万);}}}}fn
侕(j:&mut I,丆:&[L])->M{丆.iter().all(|&丗|j.乓(丗))}fn 亜(丆:&[L])->P{let mut hash:P=0xcbf29ce484222325;for 丗 in 丆{let(二,a,b,c)=match*丗{L::亢{严,x,y}=>(1,P::from(严),x,y),L::亐{七,x,y}=>(2,P::from(七),x,y),L::亱{x,y}=>(3,0,x,y),L::亗{x,y}=>(4,0,x,y),};let
亡=二|a<<8|P::from(b)<<40|P::from(c)<<48;hash=(hash^亡).wrapping_mul(0x0100000001b3);}hash}fn 侑(丢:&I,乎:&[L])->I{便(&侒(丢),乎)}fn 侒(丢:&I)->I{let mut 丄=丢.clone();丄.佝();丄}fn
便(与:&I,乎:&[L])->I{let mut 丄=与.clone();for&丗 in 乎{丄.乓(丗);}丄.佝();丄}fn 他(j:&I)->O<K<L>>{let 丂=j.両();let 丕=U[1-丂];let 伖=|主:&I|主.丝()==Some(乞::亊(丂));for q in
j.亞().iter(){if j.map().乖(q,丕)!=1{continue;}let Some((严,_))=j.仠(q)else{continue;};let(x,y)=亖(丕);let 丗=L::亢{严,x,y};let mut 主=j.clone();if 主.乓(丗)&&伖(&主){return
Some(vec![丗]);}}let 乔=侙(j,丕,j.上(丂))?;let mut 主=j.clone();(侕(&mut 主,&乔.丆)&&伖(&主)).then_some(乔.丆)}fn 兵(j:&I,一:F,乭:C)->M{let 下=倉(j,一,j.丅(一),U[1-一]);下!=乯&&j.上(一)+乭*j.丣(一)>=下}fn
偞(j:&I)->M{let 丂=j.両();{return false;}}impl 仺{fn 俺(&self,丢:&I)->M{self.佷&&丢.丝()!=Some(乞::亊(self.丂))&&!兵(丢,self.丂,僒)}fn 亄(&self)->M{self.亳>=self.丏.亍||self.丏.乛.is_some_and(|t|九::now()>=t)}fn
丙(&mut self,丢:&I,丞:&[乻],伣:C)->C{self.亳+=1;self.佱(丢,丞,伣)}fn 佱(&self,丢:&I,丞:&[乻],伣:C)->C{let l=self;if 丢.丝()==Some(乞::亊(l.丂)){return 亿;}let 仂=l.仂(丢);if 丞.is_empty(){return
l.丐(丢).saturating_add(仂);}let 伣=伣.saturating_sub(仂);let mut 以=C::MAX;let 与=侒(丢);for 乎 in 丞{以=以.min(l.丐(&便(&与,&乎.丆)));if 以<=伣{break;}}以.saturating_add(仂)}fn
仂(&self,丢:&I)->C{if self.今.is_empty(){return 0;}党(&self.今,丢,self.丂)*僂/100}fn 丐(&self,j:&I)->C{let 体=儎(j,self.丂);match&self.乗{Some(乗)if j.丝().is_none()=>体+乗.佻(j,self.丂),_=>体,}}fn
佶(&self,乆:&I,乊:&I)->O<僚>{{None}}fn 俳(&self,买:&mut Vec<乀>){if let Some(乗)=&self.乗{for 児 in&乗.伷{买.push(乀::仏(児.clone()));}}}#[allow(clippy::too_many_arguments)]fn
兏(&mut self,乊:&I,伀:C,买:&[乀],乍:&[(C,F)],乧:&mut[M],丞:&[乻],伃:&mut 价,侪:M,)->(O<(F,I,C)>,M){let mut 丑=None;let mut 佔=伀;for&(佬,三)in 乍{if 乧[三]{continue;}if 侪&&佬!=C::MAX&&佬<=佔-伀{return(丑,true);}if
self.亄(){return(丑,false);}乧[三]=true;let 丆=买[三].丆();let mut 丄=乊.clone();if!侕(&mut 丄,丆)||self.俺(&丄){伃.insert(亜(丆),C::MIN/4);continue;}let 丙=self.丙(&丄,丞,佔);伃.insert(亜(丆),丙-伀);if
丙>佔{佔=丙;丑=Some((三,丄,丙));}}(丑,false)}fn 佗(&mut self,乆:&I,丞:&[乻],传:&[P],僺:M)->亣{let l=self;let mut first=None;let mut 乊=乆.clone();let mut 丆=K::new();let
mut 伀=l.丙(&乊,丞,C::MIN);let mut 伃=价::default();let mut 买=K::new();let mut 乍=K::new();while 乊.丝().is_none()&&!l.亄(){if 丆.is_empty()&&僺{match&l.仜{Some(仜)=>买.clone_from(仜),None=>{倞(&乊,&mut
买);if let Some(乗)=l.乗.as_ref().filter(|g|g.充){买.push(乀::仏(乗.丌.clone()));}l.俳(&mut 买);l.仜=Some(买.clone());}}}else{倞(&乊,&mut 买);l.俳(&mut 买);}僳(&乊,丞,&mut
买);let 佶=l.佶(乆,&乊);乍.clear();for(三,交)in 买.iter().enumerate(){let k=亜(交.丆());let 佬=伃.get(&k).or(l.伆.get(&k)).copied();乍.push((佬.unwrap_or(C::MAX),三));}let
mut 侶=false;if!侶{乍.sort_by(|a,b|b.0 .cmp(&a.0).then(a.1 .cmp(&b.1)));}let mut 乧=vec![false;买.len()];if 丆.is_empty(){for(三,交)in 买.iter().enumerate(){乧[三]=传.contains(&亜(交.丆()));}}let
mut 丑=None;for 侪 in[true,false]{let(丯,兩)=l.兏(&乊,伀,&买,&乍,&mut 乧,丞,&mut 伃,侪,);丑=丯;if 丑.is_some()||!兩{break;}}let Some((三,丄,丙))=丑 else{break;};if 丆.is_empty(){first=Some(亜(买[三].丆()));}丆.extend_from_slice(买[三].丆());乊=丄;伀=丙;}for(k,亶)in
伃{let 値=l.伆.entry(k).or_insert(亶);*値=(*値).max(亶);}亣{丆,丢:乊,first,不:None,}}fn 仛(&self,丄:&I)->K<K<L>>{let mut 万=K::new();if 丄.丝().is_some(){return 万;}let
乌=丄.両();let 上=丄.上(乌);if let Some(乔)=侙(丄,U[self.丂],上){万.push(乔.丆);}for 丫 in 倏(丄,俐+僅,上,僄){万.push(丫.丆);}let mut 借=K::new();償(丄,&mut 借);万.push(借);let mut 丠=仺{丂:乌,乌:true,丏:乘{亍:僆,..self.丏},亳:0,伆:价::default(),仜:None,佷:false,乗:None,企:(0,0),今:K::new(),};万.push(丠.佗(丄,&[],&[],true).丆);万.retain(|丆|!丆.is_empty()
);万}fn 俴(&self,丢:&I)->K<乻>{let 与=侒(丢);self.仛(&与).into_iter().map(|丆|{let 伦=self.丐(&便(&与,&丆));乻{丆,伦}}).collect()}fn 亴(&mut self,乆:&I,交:&乀,丞:&[乻])->O<亣>{let
mut 中=乆.clone();if!侕(&mut 中,交.丆())||self.俺(&中){return None;}self.亳+=1;let 乫=self.佗(&中,丞,&[],false);let mut 丆=交.丆().to_vec();丆.extend_from_slice(&乫.丆);Some(亣{丆,丢:乫.丢,first:Some(亜(交.丆())),不:None,})}fn
伫(&self,丌:&亣,丞:&[乻])->C{let 丙=self.佱(&丌.丢,丞,C::MIN);match&丌.不{Some(不)if!不.is_empty()=>丙.min(self.佱(&丌.丢,不,C::MIN)),_=>丙,}}}impl 仺{fn 儆(&mut self,两:&[亣],乐:&[O<C>],丞:&[乻],(乵,了):(O<F>,F),丏:乘,么:&mut
亁,)->O<F>{let 乵=乵?;let 兡=|三:F|乐[三].unwrap_or(C::MIN);let mut 乍:K<F> =(0..两.len()).collect();乍.sort_by_key(|&三|伙(兡(三)));let mut 事:K<F> =乍.into_iter().take(了).collect();if!事.contains(&乵){事.push(乵);}let
mut 亨:K<K<I>> =K::new();for&三 in&事{let 丌=&两[三];let mut 做=K::new();if 丌.丢.丝().is_none(){let mut 丽:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for 乎 in
丞.iter().chain(不){if!丽.contains(&乎.丆.as_slice()){丽.push(&乎.丆);做.push(侑(&丌.丢,&乎.丆));}}}亨.push(做);}let 乬:F=亨.iter().map(K::len).sum();self.企=(事.len(),乬);let
mut 丸=乬;let mut 丑:O<(C,M,F)> =None;for(乪,&三)in 事.iter().enumerate(){let mut 乕=if 亨[乪].is_empty(){self.伫(&两[三],丞)}else{C::MAX};for 仮 in&亨[乪]{let 丐=self.儯(仮,丏,丸,么);丸-=1;乕=乕.min(丐);}let
亜=(乕,三==乵,伙(乪));let 侗=丑.is_none_or(|(d,t,r)|亜>(d,t,伙(r)));if 侗{丑=Some((乕,三==乵,乪));}}丑.map(|(_,_,乪)|事[乪])}fn 儯(&self,j:&I,丏:乘,丸:F,么:&mut 亁,)->C{if j.丝().is_some(){return
self.丐(j);}let 井=丸.max(1);let 伋=match 丏.乕{Some(乕)=>{let 乩=九::now();let 仳=乕.saturating_duration_since(乩).div_f64(井 as 乷);乘{乛:Some(乩+仳.mul_f64(0.6)),临:Some(乩+仳),乕:None,亍:P::MAX,}}None=>乘{乛:None,临:None,乕:None,亍:(丏.亍/井
as P).max(1),},};let 丨=俁(j,伋,么,None,(None,None));丨.丙.unwrap_or_else(||self.丐(j))}}fn 允(乐:&[O<C>],侹:&[M],(乹,三):(C,F),丬:C,mut 佩:impl FnMut(F)->C,)->O<F>{let
mut 仿=(佩(三),三);for(业,丙)in 乐.iter().enumerate(){let 佘=丙.is_some_and(|丙|丙>=乹.saturating_sub(丬));if 业==三||!佘||!侹[业]{continue;}let 丐=佩(业);if 丐>仿.0{仿=(丐,业);}}(仿.1!=三).then_some(仿.1)}fn
儱(丏:乘,井:Z)->乘{let 乩=九::now();let 佯=乷::from(井)/100.0;let 丫=|t:九|乩+t.saturating_duration_since(乩).mul_f64(佯);乘{乛:丏.乛.map(丫),临:丏.临.map(丫),乕:None,亍:(优::from(丏.亍)*优::from(井)/100).max(1)as
P,}}impl 仺{fn 兂(&self,两:&[亣],乐:&[O<C>],丞:&[乻],(乹,三):(C,F),(丬,以):(C,F),)->O<F>{let l=self;let 佩=|丌:&亣|{if 丌.丢.丝()==Some(乞::亊(l.丂)){return 亿;}let 仂=l.仂(&丌.丢);let
不=丌.不.as_deref().unwrap_or(&[]);let mut 代:K<C> =丞.iter().chain(不).map(|乎|l.丐(&侑(&丌.丢,&乎.丆))).collect();if 代.is_empty(){return l.丐(&丌.丢).saturating_add(仂);}代.sort_unstable();代.truncate(以.max(1));let
伓:C=代.iter().fold(0i64,|a,&v|a.saturating_add(v));(伓/代.len()as C).saturating_add(仂)};let 侹:K<M> =两.iter().map(|丌|丌.不.is_some()).collect();允(乐,&侹,(乹,三),丬,|i|佩(&两[i]))}fn
儲(&self,两:&[亣],乐:&[O<C>],丞:&[乻],(乵,乨):(O<F>,佉),(亵,么):(乘,&mut 亁),)->O<F>{let 乵=乵?;let 伍=Duration::from_secs_f64(傥/1e6*佽().min(100.0),);let 亵=乘{临:亵.临.map(|临|临.checked_sub(伍).unwrap_or(临)),..亵};let
二=if 乨.仮==争::佅{争::佅}else{争::仼};let mut 乍:K<F> =(0..两.len()).filter(|&三|三!=乵&&乐[三].is_some()).collect();乍.sort_by_key(|&三|伙(乐[三]));let 事:K<F> =std::iter::once(乵).chain(乍).take(乨.事.max(1)).collect();let
mut 亨:K<K<I>> =K::new();for&三 in&事{let 丌=&两[三];let mut 亻:K<(C,I)> =K::new();if 丌.丢.丝().is_none(){let mut 丽:K<&[L]> =K::new();let 不=丌.不.iter().flatten();for
乎 in 丞.iter().chain(不){if!丽.contains(&乎.丆.as_slice()){丽.push(&乎.丆);let 中=侑(&丌.丢,&乎.丆);亻.push((self.丐(&中),中));}}}亻.sort_by_key(|(伦,_)|*伦);亻.truncate(乨.仛.max(1));亨.push(亻.into_iter().map(|(_,中)|中).collect());}let
乬:F=亨.iter().map(K::len).sum();let 円=if 乨.举{优::from(亵.亍)*傈/100}else{优::from(亵.亍)*优::from(100-乨.井.min(100))/100};let 儺=Duration::from_secs_f64(傴/1e6*佽().min(100.0),);let
儌=(円/乬.max(1)as 优).max(1)as P;let mut 丸=乬;let mut 丑:O<(C,M,F)> =None;for(乪,&三)in 事.iter().enumerate(){let mut 乕=if 亨[乪].is_empty(){self.伫(&两[三],丞)}else{C::MAX};let
倚=|丸:F|match 亵.临{Some(临)if 乨.举=>{临.saturating_duration_since(九::now()).div_f64(丸.max(1)as 乷)>=儺}_=>true,};let mut 二=二;let mut 倃=true;if 乨.举&&二==争::仼&&!亨[乪].is_empty()&&!倚(丸){if
乨.仮==争::俘{二=争::佅;}else if 乪==0{return None;}else{丸-=亨[乪].len();continue;}}for 仮 in&亨[乪]{if 亵.临.is_some_and(|临|九::now()>=临){return 丑.map(|(_,_,乪)|事[乪]);}if
二==争::仼&&!倚(丸){倃=false;丸-=1;continue;}let mut 伋=乘{乛:None,临:None,乕:None,亍:儌,};if let Some(临)=亵.临{let 乩=九::now();let 仳=临.saturating_duration_since(乩).div_f64(丸.max(1)as
乷);let 乛=if 二==争::仼{0.6}else{0.9};伋.乛=Some(乩+仳.mul_f64(乛));伋.临=Some(乩+仳);伋.亍=P::MAX;}let 丐=self.儰(仮,二,伋,么);丸-=1;乕=乕.min(丐);}if!倃{if 乪==0{return None;}continue;}let
亜=(乕,三==乵,伙(乪));let 侗=丑.is_none_or(|(d,t,r)|亜>(d,t,伙(r)));if 侗{丑=Some((乕,三==乵,乪));}}丑.map(|(_,_,乪)|事[乪])}fn 儰(&self,j:&I,二:争,丏:乘,么:&mut 亁)->C{if j.丝().is_some(){return
self.丐(j);}match 二{争::仼=>{let 丨=俁(j,丏,么,None,(None,None));丨.丙.unwrap_or_else(||self.丐(j))}争::佅|争::俘=>{if 他(j).is_some(){return 亿;}let mut 为=仺{丂:self.丂,乌:false,丏,亳:0,伆:价::default(),仜:None,佷:偞(j),乗:None,企:(0,0),今:K::new(),};let
丌=为.佗(j,&[],&[],true);为.佱(&丌.丢,&[],C::MIN)}}}}fn 倪(两:&[亣],丢:&I)->O<K<乻>>{两.iter().find(|p|p.不.is_some()&&p.丢.兠(丢)).and_then(|p|p.不.clone())}fn 兙(丯:&[乻],丞:&mut
Vec<乻>)->M{let 乂:K<_> =丞.iter().map(|r|r.丆.clone()).collect();for 乎 in 丯{if 丞.iter().any(|r|r.丆==乎.丆){continue;}丞.push(乎.clone());}丞.sort_by_key(|乎|乎.伦);丞.truncate(傯);丞.iter().map(|r|&r.丆).ne(&乂)}fn
俀(j:&I,丏:乘,么:&mut 亁)->位{偤(j,丏,么,None)}fn 偤(j:&I,丏:乘,么:&mut 亁,乗:O<会>,)->位{let 偬=儩(j.乄());let 亄=(傂!=0&&倘(j.乄())&&他(j).is_none()).then(||兯(j)).filter(|(_,丧)|!丧.is_empty());let
乒=亄.as_ref().map_or(j,|(中,_)|中);let 偎=(僎!=0&&倘(j.乄())&&他(乒).is_none()).then(||兣(乒)).filter(|(_,丅)|!丅.is_empty());let 乒=偎.as_ref().map_or(乒,|(中,_)|中);let
倨=(偬&&傜!=0&&他(乒).is_none()).then(||優(乒)).filter(|(_,丧)|!丧.is_empty());let 体=倨.as_ref().map_or(乒,|(中,_)|中);let mut 丨=俁(体,丏,么,乗,(俓,傤));if let Some((_,丧))=倨{丨.丆.splice(0..0,丧);}if
let Some((_,丅))=偎{丨.丆.splice(0..0,丅);}if let Some((_,丧))=亄{丨.丆.splice(0..0,丧);}if 偬&&false{丨.丆=冁(j,&丨.丆);}丨}fn 俁(j:&I,丏:乘,么:&mut 亁,乗:O<会>,(乕,乨):(O<F>,O<佉>),)->位{let
丂=j.両();let mut 丨=位::default();if j.丝().is_some(){return 丨;}if let Some(丆)=他(j){丨.丆=丆;丨.丙=Some(亿);return 丨;}let 丮=|井:乷|match(丏.乛,丏.临){(Some(乛),Some(临))=>Some(乛+(临-乛).mul_f64(井)),_=>None,};if
傑.is_some_and(|与|j.乄()>=与){么.丢();}if 么.兓(j){let 丆=么.与(j,丮(0.4));let 僷=丆.iter().any(|丗|{matches!(丗,L::亐{..}|L::亱{..}|L::亗{..})});let 仅=傏&&!僷&&j.乄()>=傐&&j.上(丂)>=傎;if!仅{丨.么=true;丨.丆=丆;return
丨;}么.丢();}let 亵=丏;let 丏=乨.filter(|乨|!乨.举).map_or(丏,|乨|儱(丏,乨.井));let 丮=|井:乷|match(丏.乛,丏.临){(Some(乛),Some(临))=>Some(乛+(临-乛).mul_f64(井)),_=>None,};let mut
为=仺{丂,乌:false,丏:乘{乛:丮(偻),..丏},亳:0,伆:价::default(),仜:None,佷:偞(j),乗,企:(0,0),今:{今(j,丂)},};let mut 丞=K::new();let mut 两:K<亣> =K::new();let mut 传=K::new();let
mut 佟=false;let mut 亴:K<乀> =K::new();let mut 乒=为.乗.as_ref().filter(|g|g.乒).map(|g|乀::仏(g.丌.clone()));while 丨.侜<储&&(两.is_empty()||!为.亄()){let 侽=match 乒.take(){Some(交)=>为.亴(j,&交,&丞),None=>None,};let
丌=if let Some(丌)=侽{丌}else if 佟{let Some(交)=亴.pop()else{break;};match 为.亴(j,&交,&丞){Some(丌)=>丌,None=>continue,}}else{为.佗(j,&丞,&传,true)};丨.侜+=1;let 偌=两.iter().any(|p|p.丆==丌.丆);let
first=丌.first;let 偛=为.亄();let mut 丌=丌;let mut 倳=false;if!偛&&!偌{let 丯=倪(&两,&丌.丢).unwrap_or_else(||为.俴(&丌.丢));倳=兙(&丯,&mut 丞);丌.不=Some(丯);}if!偌{两.push(丌);}if
偛{break;}if!倳&&!佟{match first{Some(first)=>传.push(first),None=>{佟=true;亴=为.仜.clone().unwrap_or_default();亴.retain(|a|!传.contains(&亜(a.丆())));let 佶=为.佶(j,j);let
亶=|a:&乀|{为.伆.get(&亜(a.丆())).copied().unwrap_or(C::MIN)};let mut 侶=false;if!侶{亴.sort_by_key(亶);}}}}}let 儍=!为.亄();丨.亴=F::from(佟);丨.亳=为.亳;丨.丞=丞.len();丨.两=两.len();let
侩=||丏.临.is_some_and(|t|九::now()>=t);let mut 乐:K<O<C>> =vec![None;两.len()];for 三 in(0..两.len()).rev(){if 三+1<两.len()&&侩(){break;}乐[三]=Some(为.伫(&两[三],&丞));}let
仰=|乐:&[O<C>]|{let mut 丑:O<(C,F)> =None;for(三,丙)in 乐.iter().enumerate().rev(){if let Some(丙)=*丙{if 丑.is_none_or(|(乹,_)|丙>乹){丑=Some((丙,三));}}}丑};let mut
丑=仰(&乐);为.丏.乛=丏.临;while let Some((_,三))=丑{if 两[三].不.is_some()||侩(){break;}let 丯=倪(&两,&两[三].丢).unwrap_or_else(||为.俴(&两[三].丢));两[三].不=Some(丯);丨.倂+=1;乐[三]=Some(为.伫(&两[三],&丞));丑=仰(&乐);}if
let(Some((丬,以)),Some((乹,三)))=(傶,丑){if!侩(){if let Some(业)=为.兂(&两,&乐,&丞,(乹,三),(丬,以)){丑=Some((乐[业].unwrap_or(C::MIN),业));}}}if let Some(乨)=乨.filter(|乨|!乨.举||儍){let
乵=丑.map(|(_,三)|三);let 仿=为.儲(&两,&乐,&丞,(乵,乨),(亵,么));if let Some(三)=仿{丑=Some((乐[三].unwrap_or(C::MIN),三));}}else if let Some(了)=乕{let 侽=九::now();for(三,丙)in
乐.iter_mut().enumerate(){丙.get_or_insert_with(||为.伫(&两[三],&丞));}丑=仰(&乐);let 乵=丑.map(|(_,三)|三);let 侞=为.儆(&两,&乐,&丞,(乵,了),丏,么);if let Some(三)=侞{丑=Some((乐[三].unwrap_or(C::MIN),三));}eprintln!("DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",j.乄(),为.企.0,为.企.1,J::from(侞.is_some()&&侞!=乵),侽.elapsed
().as_secs_f64()*1000.0);}丨.丙=丑.map(|(丙,_)|丙);if let Some((_,三))=丑{丨.偝=为.乗.as_ref().is_some_and(|g|!g.丌.is_empty()&&两[三].丆.starts_with(&g.丌));丨.伷=为.乗.as_ref().map_or(0,|g|{g.伷.iter().filter(|p|p.iter().all(|c|两[三].丆.contains(c))).count()});let
mut 乚=j.clone();for&丗 in&两[三].丆{if 乚.乓(丗){丨.丆.push(丗);}}}丨}fn 兒(丏:&dyn Fn(九,Z)->乘,mut 么:亁,侨:impl BufRead,佮:impl Write,)->Result<(),乥>{let mut 兞=俣::default();乭(侨,佮,|伈,亠,与,乒|match
I::read(伈,亠,亘::侂,与){Ok(j)=>{let 产=乗(&j,&mut 兞);let 丨=match 产{Some(乗)=>{偤(&j,丏(乒,与),&mut 么,Some(乗))}None=>俀(&j,丏(乒,与),&mut 么),};eprintln!("turn {}: climbs {} tries {} memory {} checks {} forced {} strategic {} {} {:?}",与,丨.侜,丨.亳,丨.丞,丨.倂,丨.亴,J::from(丨.偝),丨.伷,乒.elapsed());僩(&丨.丆)}Err(仫)=>{eprintln!("plan: cannot read the input: {}"
,仫);"WAIT".to_string()}},)}#[derive(Default)]struct 俣{冝:BTreeMap<Z,F>,}struct 会{丌:K<L>,充:M,乒:M,伷:K<K<L>>,兄:K<(F,C,C)>,偃:C,}impl 会{fn 佻(&self,j:&I,一:F)->C{if
self.偃==0{return 0;}let(丼,丠)=(j.丁(一),j.丁(1-一));let mut 乬=0;for&(q,丐,伱)in&self.兄{乬+=if 丼.丈(q){丐}else if 丠.丈(q){-丐}else{伱};}self.偃*乬/4}}fn 乗(j:&I,丞:&mut
俣)->O<会>{let 乩=j.乄();{return None;}}const 傝:F=8;enum 偹{冚,}struct 僡{一:F,d:[J;Q],乳:G,伅:G,乼:偹,农:M,上:C,}const 偷:乷=45.0;const 傇:乷=800.0;const 俫:乷=1.0;const
働:乷=0.7;fn 丏(乒:九,与:Z)->乘{if let Some(亍)=冘("CG_FIXED_ITERS").ok().and_then(|n|n.trim().parse().ok()).filter(|&n|n>0){return 乘{乛:None,临:None,乕:None,亍,};}let
俀=if 与==1{俫.min(10.0)}else{俫};let 伒=(佽()*俀).min(100.0);let 儿=if 与==1{傇}else{偷};let 个=Duration::from_secs_f64(儿/1000.0*伒);let 乕=俓.map(|_|{let 伒=佽().min(100.0);乒+Duration::from_secs_f64(偽/1000.0*伒)});乘{乛:Some(乒+个.mul_f64(働)),临:Some(乒+个),乕,亍:P::MAX,}}const
傽:F=8;const 傷:仐=仐{丛:2,丣:0,上:1,丫:1,乳:2,伾:2,丵:4,仴:1,书:0,侖:false,乍:傾,};const 僃:Z=0;const 傾:亏=亏::侅{什:6};const 傼:J=J::MAX;const 傹:C=1;const 僝:仧=仧::俎;const 傺:C=16;const
傸:C=0;const 傻:F=32;fn 么()->亁{兊(傻)}fn 兊(了:F)->亁{let 亮=仑::任{乭:傽,了,丿:傷,佲:僃,};let 丷=僊.iter().map(|&习|丰{佳:傼,仃:傹,佢:傺,佐:傸,..习}).collect();亁::丹(亮,丷,丰::低).冖(僝)}fn
main(){let 共=io::stdin();let 兲=io::stdout();if let Err(仫)=兒(&丏,么(),共.lock(),兲.lock()){eprintln!("plan: {}",仫);std::process::exit(1);}}const 僞:&str="CG_TIME_SCALE";fn
佽()->乷{兎(冘(僞).ok().as_deref())}fn 兎(丐:O<&str>)->乷{丐.and_then(|亠|亠.trim().parse::<乷>().ok()).filter(|伒|伒.is_finite()&&*伒>0.0).unwrap_or(1.0)}const _:()=assert!(傆==16);const
傆:F=16;const 偺:乷=0.4;const 傰:J=4;#[derive(Clone,Copy)]struct 伞{书:G,倁:G,伮:G,}impl 伞{fn 伴(j:&I)->伞{let(a,伥)=倽(j,U[0]);let(b,作)=倽(j,U[1]);let 乬=a[U[1]];let
儳=伥[U[1]];let mut 乤=伞{书:G::T,倁:G::T,伮:G::T,};for q in j.map().世.iter(){if 伥[q]==J::MAX||作[q]==J::MAX{continue;}if 伥[q].abs_diff(作[q])<=1{乤.倁.並(q);}if 伥[q].abs_diff(作[q])<=傰{乤.伮.並(q);}let
兆=佁::from(伥[q])+佁::from(作[q])==佁::from(儳);if 乬>0.0&&兆&&q!=U[0]&&q!=U[1]&&a[q]*b[q]/乬>=偺{乤.书.並(q);}}乤}fn 佪(&self)->G{self.书&self.伮}}fn 兴(j:&I,六:G)->[J;Q]{let
世=j.map().世;let mut 万=[J::MAX;Q];let mut 亟=六&世;let mut 产=亟;let mut 东=0u8;while!产.is_empty(){for q in 产.iter(){万[q]=东;}let 丄=(产.且()&世).专(亟);亟|=丄;产=丄;东=东.saturating_add(1);}万}fn
倽(j:&I,丒:F)->([乷;Q],[J;Q]){let 乙=兴(j,G::q(丒));let mut 乍:K<F> =j.map().世.iter().filter(|&c|乙[c]!=J::MAX).collect();乍.sort_by_key(|&c|乙[c]);let mut 丱=[0.0;Q];丱[丒]=1.0;for
q in 乍{if q==丒{continue;}let 乁=G::q(q).且()&j.map().世;丱[q]=乁.iter().filter(|&n|乙[n]!=J::MAX&&乙[n]+1==乙[q]).map(|n|丱[n]).sum();}(丱,乙)}const Y:F=12;const
Q:F=Y*Y;const 予:F=4*Y;const 亲:P=(1<<予)-1;const 佃:P=1|1<<12|1<<24|1<<36;const 侃:P=佃<<11;const 俨:P=(1<<Y)-1;static 偲:[[P;3];Q]=僫();const fn 僫()->[[P;3];Q]{let
mut 偡=[[0u64;3];Q];let mut q=0;while q<Q{let(x,y)=(q%Y,q/Y);let mut 丄=[F::MAX;4];if y>0{丄[0]=q-Y;}if y+1<Y{丄[1]=q+Y;}if x>0{丄[2]=q-1;}if x+1<Y{丄[3]=q+1;}let
mut i=0;while i<4{if 丄[i]!=F::MAX{偡[q][丄[i]/予]|=1<<(丄[i]%予);}i+=1;}q+=1;}偡}#[derive(Clone,Copy,Debug,PartialEq)]struct G([P;3]);impl G{const T:G=G([0;3]);const
偱:G=G([亲;3]);#[inline]fn q(q:F)->G{let mut 乱=G::T;乱.並(q);乱}#[inline]fn 乁(q:F)->G{G(偲[q])}#[inline]fn 丈(self,q:F)->M{(self.0[q/予]>>(q%予))&1!=0}#[inline]fn
並(&mut self,q:F){self.0[q/予]|=1<<(q%予);}#[inline]fn clear(&mut self,q:F){self.0[q/予]&=!(1<<(q%予));}#[inline]fn is_empty(self)->M{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn
亼(self)->[P;3]{self.0}#[inline]fn count(self)->Z{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 专(self,业:G)->G{G([self.0[0]&!业.0[0],self.0[1]&!业.0[1],self.0[2]&!业.0[2],])}#[inline]fn
iter(self)->侁{侁{侭:self.0,丮:0,}}#[inline]fn 併(self)->G{let[a,b,c]=self.0;G([(a>>Y)|((b&俨)<<(予-Y)),(b>>Y)|((c&俨)<<(予-Y)),c>>Y,])}#[inline]fn 佴(self)->G{let[a,b,c]=self.0;G([(a<<Y)&亲,((b<<Y)&亲)|(a>>(予-Y)),((c<<Y)&亲)|(b>>(予-Y)),])}#[inline]fn
偐(self)->G{let[a,b,c]=self.0;G([(a>>1)&!侃&亲,(b>>1)&!侃&亲,(c>>1)&!侃&亲,])}#[inline]fn 偑(self)->G{let[a,b,c]=self.0;G([(a<<1)&!佃&亲,(b<<1)&!佃&亲,(c<<1)&!佃&亲,])}#[inline]fn
且(self)->G{let l=self;l.併()|l.佴()|l.偐()|l.偑()}}impl BitAnd for G{type Output=G;#[inline]fn bitand(self,业:G)->G{G([self.0[0]&业.0[0],self.0[1]&业.0[1],self.0[2]&业.0[2],])}}impl
BitOr for G{type Output=G;#[inline]fn bitor(self,业:G)->G{G([self.0[0]|业.0[0],self.0[1]|业.0[1],self.0[2]|业.0[2],])}}impl BitOrAssign for G{#[inline]fn bitor_assign(&mut
self,业:G){*self=*self|业;}}impl Not for G{type Output=G;#[inline]fn not(self)->G{G::偱.专(self)}}struct 侁{侭:[P;3],丮:F,}impl Iterator for 侁{type Item=F;#[inline]fn
next(&mut self)->O<F>{let l=self;while l.丮<3{let 佨=l.侭[l.丮];if 佨!=0{l.侭[l.丮]=佨&(佨-1);return Some(l.丮*予+佨.trailing_zeros()as F);}l.丮+=1;}None}}#[derive(Clone,Copy,PartialEq)]enum
L{亢{严:Z,x:J,y:J},亐{七:J,x:J,y:J},亱{x:J,y:J},亗{x:J,y:J},}impl L{fn 兿(&self)->乥{match*self{L::亢{严,x,y}=>format!("MOVE {} {x} {y}",严),L::亐{七,x,y}=>format!("TRAIN {} {x} {y}",七),L::亱{x,y}=>format!("BUILD MINE {x} {y}"),L::亗{x,y}=>format!("BUILD TOWER {x} {y}"),}}}fn
僩(丆:&[L])->乥{if 丆.is_empty(){return "WAIT".to_string();}let mut 久=乥::with_capacity(16*丆.len());for(三,丗)in 丆.iter().enumerate(){if 三>0{久.push(';');}久.push_str(&丗.兿());}久}#[derive(Clone,Copy,PartialEq,Default)]enum
亘{住,军,僧,#[default]侂,}impl 亘{fn 亪(self)->J{match self{亘::住=>1,_=>3,}}fn 佑(self)->M{matches!(self,亘::僧|亘::侂)}fn 伟(self)->M{self==亘::侂}}const 亙:J=J::MAX;struct
亾{乶:G,世:G,丩:G,乖:Box<[J]>,且:[[[J;4];Q];2],}thread_local!{static 傣:RefCell<O<Arc<亾>>> =const{RefCell::new(None)};}impl 亾{fn 全(乶:G,丩:G)->Arc<亾>{傣.with(|仆|{let
mut 仆=仆.borrow_mut();if let Some(伌)=仆.as_ref(){if 伌.乶==乶&&伌.丩==丩{return Arc::clone(伌);}}let 伌=Arc::new(亾::何(乶,丩));*仆=Some(Arc::clone(&伌));伌})}fn 何(乶:G,丩:G)->亾{let
世=!乶;const 像:[[(亽,亽);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let mut 且=[[[亙;4];Q];2];for(一,丟)in 像.iter().enumerate(){for q in
世.iter(){let(x,y)=((q%Y)as 亽,(q/Y)as 亽);let mut 丱=0;for&(侟,侠)in 丟{let(伲,伳)=(x+侟,y+侠);if(0..Y as 亽).contains(&伲)&&(0..Y as 亽).contains(&伳){let 丄=伳 as F*Y+伲
as F;if 世.丈(丄){且[一][q][丱]=丄 as J;丱+=1;}}}}}let mut 乖=vec![亙;Q*Q].into_boxed_slice();let mut 侵=[0u8;Q];for 丒 in 世.iter(){let 仝=&mut 乖[丒*Q..(丒+1)*Q];仝[丒]=0;侵[0]=丒
as J;let(mut 侥,mut 侾)=(0,1);while 侥<侾{let q=侵[侥]as F;侥+=1;for&丄 in&且[0][q]{if 丄!=亙&&仝[丄 as F]==亙{仝[丄 as F]=仝[q]+1;侵[侾]=丄;侾+=1;}}}}亾{乶,世,丩,乖,且,}}#[inline]fn
乖(&self,丒:F,乜:F)->J{self.乖[丒*Q+乜]}}const 傮:Z=100;const 亰:C=15;const 僣:[C;3]=[1,4,20];const U:[F;2]=[0,Q-1];#[derive(Clone,Copy,PartialEq)]enum 乞{亊(F),但,}enum
亇{侌,例(F),佊(F),}#[derive(Clone)]struct I{map:Arc<亾>,串:亘,不:[G;2],丁:[G;2],丼:G,乢:G,丅:[G;2],七:[G;3],享:G,仡:[Z;Q],上:[C;2],丣:[C;2],両:F,乄:Z,仙:Z,丝:O<乞>,付:M,伭:[M;2],}impl
I{fn 兠(&self,业:&I)->M{let l=self;Arc::ptr_eq(&l.map,&业.map)&&l.串==业.串&&l.不==业.不&&l.丁==业.丁&&l.丼==业.丼&&l.乢==业.乢&&l.丅==业.丅&&l.七==业.七&&l.享==业.享&&l.仡==业.仡&&l.上==业.上&&l.丣==业.丣&&l.両==业.両&&l.乄==业.乄&&l.仙==业.仙&&l.丝==业.丝}}fn
儠(mut 丶:G,不:G)->G{loop{let 丄=(丶|丶.且())&不;if 丄==丶{return 丶;}丶=丄;}}fn 儬(儮:G,q:F)->M{const 僈:[(亽,亽);8]=[(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),];let
介=Y as 亽;let(x,y)=((q%Y)as 亽,(q/Y)as 亽);let mut 伬=[false;8];for(侲,&(侟,侠))in 伬.iter_mut().zip(僈.iter()){let(伲,伳)=(x+侟,y+侠);*侲=(0..介).contains(&伲)&&(0..介).contains(&伳)&&儮.丈((伳*介+伲)as
F);}let Some(乒)=伬.iter().position(|&侲|!侲)else{return true;};let mut 偉=0;let mut 乴=false;let mut 佤=false;for 东 in 1..=8{let 丮=(乒+东)%8;if 伬[丮]{if!佤{佤=true;乴=false;}乴|=丮%2==0;}else
if 佤{佤=false;偉+=F::from(乴);}}偉<=1}fn 倠(丶:G,不:G,q:F)->G{let 乁=G::乁(q);if!(乁&丶).is_empty()&&(乁&不).专(丶).is_empty(){丶|G::q(q)}else{儠(丶,不)}}fn 些(不:G,伇:F)->G{if!不.丈(伇){return
G::T;}let mut 丶=G::q(伇);loop{let 丄=(丶|丶.且())&不;if 丄==丶{return 丶;}丶=丄;}}impl I{fn 両(&self)->F{self.両}fn 乄(&self)->Z{self.乄}fn 丝(&self)->O<乞>{self.丝}fn 串(&self)->亘{self.串}fn
伎(&self,一:F)->C{let l=self;let 丅=l.丅[一];l.上[一]+10*C::from((丅&l.七[0]).count())+20*C::from((丅&l.七[1]).count())+30*C::from((丅&l.七[2]).count())}fn 上(&self,一:F)->C{self.上[一]}fn
丣(&self,一:F)->C{self.丣[一]}fn 俈(&self,一:F)->F{self.丅[一].count()as F}fn map(&self)->&亾{&self.map}fn 丘(&self,一:F)->G{self.不[一]}fn 丁(&self,一:F)->G{self.丁[一]}fn
丅(&self,一:F)->G{self.丅[一]}fn 仠(&self,q:F)->O<(Z,J)>{let l=self;(l.丅[0]|l.丅[1]).丈(q).then(||(l.仡[q],l.侫(q)))}fn 亞(&self)->G{self.丅[self.両]&self.享}fn 丧(&self)->G{self.丼}fn
乣(&self)->G{self.乢}fn 冈(&self,q:F)->O<J>{(q<Q&&(self.丅[0]|self.丅[1]).丈(q)).then(||self.侫(q))}fn 仢(&self,七:J)->G{debug_assert!((1..=3).contains(&七));self.七[F::from(七)-1]}fn
兰(&mut self,一:F){let l=self;let 再=l.付;if l.付{debug_assert_eq!(l.丁,[些(l.不[0],U[0]),些(l.不[1],U[1])]);}else{l.丁=[些(l.不[0],U[0]),些(l.不[1],U[1])];l.付=true;}let
儃=l.丅[一].专(l.丁[一]);l.侸(儃);if!(再&&l.伭==[true;2]){l.倅();}debug_assert_eq!(l.丣,[l.佥(0),l.佥(1)]);l.上[一]+=l.丣[一];if l.上[一]<0{l.上[一]=0;l.侸(l.丅[一]);l.伭[一]=false;}l.享|=l.丅[一];}fn
倅(&mut self){for 一 in 0..2{self.倄(一);}}fn 倄(&mut self,一:F){self.丣[一]=self.佥(一);self.伭[一]=true;}fn 佥(&self,一:F)->C{let l=self;let 丁=l.丁[一];let 丅=丁&l.丅[一];let
mut 丣=C::from(丁.count())+4*C::from((丁&l.丼).count());for(七,冊)in 僣.iter().enumerate(){丣-=冊*C::from((丅&l.七[七]).count());}丣}fn 佝(&mut self){let l=self;if l.丝.is_some(){return;}if
l.両==1{if l.乄>=傮{l.丝=Some(match l.伎(0).cmp(&l.伎(1)){俊=>乞::亊(0),俋=>乞::亊(1),俉=>乞::但,});return;}l.乄+=1;}l.両=1-l.両;l.兰(l.両);}fn 侳(&mut self,丆:&[L]){let l=self;if
l.丝.is_some(){return;}let 侢=l.仙;for&丗 in 丆{if l.儉(丗,侢){continue;}l.乓(丗);if l.丝.is_some(){return;}}l.佝();}fn 儉(&self,丗:L,侢:Z)->M{let l=self;match 丗{L::亢{严,x,y}=>{l.仾(x,y).is_none()||严>=侢||l.候(l.両,严).is_none()}L::亐{七,x,y}=>{l.仾(x,y).is_none()||七==0||七>l.串.亪()}L::亱{x,y}|L::亗{x,y}=>{l.仾(x,y).is_none()}}
}#[inline]fn 仾(&self,x:J,y:J)->O<F>{let(x,y)=(F::from(x),F::from(y));(x<Y&&y<Y&&!self.map.乶.丈(y*Y+x)).then_some(y*Y+x)}fn 候(&self,一:F,严:Z)->O<F>{self.丅[一].iter().find(|&q|self.仡[q]==严)}#[inline]fn
侫(&self,q:F)->J{if self.七[0].丈(q){1}else if self.七[1].丈(q){2}else{3}}fn 伡(&self,乌:F)->G{let 乣=self.乢&self.不[乌];let 丁=self.丁[乌];乣|(丁&(丁&乣).且())}fn 亂(&self,一:F,七:J)->G{let
l=self;debug_assert!((1..=3).contains(&七));let 乌=1-一;let 丅=l.丅[0]|l.丅[1];let 伩=l.仕();let 冇=match 七{1 if l.串==亘::住=>l.七[1]|l.七[2],1=>丅,2=>l.七[1]|l.七[2],_=>G::T,};let
亂=伩|l.不[乌].专(冇);if 七<3{亂.专(l.伡(乌))}else{亂}}fn 佞(&self,一:F)->[G;3]{let l=self;let 乌=1-一;let 丅=l.丅[0]|l.丅[1];let 伩=l.仕();let 丠=l.不[乌];let 伺=l.七[1]|l.七[2];let
冎=if l.串==亘::住{伺}else{丅};let 伡=l.伡(乌);let 仨=[(伩|丠.专(冎)).专(伡),(伩|丠.专(伺)).专(伡),伩|丠,];debug_assert!((1..=3u8).all(|七|仨[F::from(七)-1]==l.亂(一,七)));仨}fn 佖(&self,一:F,七:J,q:F)->M{let
l=self;let 乌=1-一;let 倣=l.丅[0].丈(q)||l.丅[1].丈(q);let 俿=if l.不[乌].丈(q){let 伺=l.七[1].丈(q)||l.七[2].丈(q);let 僱=match 七{1 if l.串==亘::住=>!伺,1=>!倣,2=>!伺,_=>true,};僱&&(七>=3||!l.僵(乌,q))}else{l.map.世.丈(q)&&!倣&&!l.丼.丈(q)&&!l.乢.丈(q)&&q!=U[0]&&q!=U[1]};debug_assert_eq!(俿,l.亂(一,七).丈(q));俿}fn
僵(&self,乌:F,q:F)->M{let l=self;let 伅=|丮:F|l.乢.丈(丮)&&l.丁[乌].丈(丮);l.乢.丈(q)||(l.丁[乌].丈(q)&&l.map.且[0][q].iter().take_while(|&&丄|丄!=亙).any(|&丄|伅(F::from(丄))))}fn
倴(&self,一:F,q:F)->M{let 丁=self.丁[一];丁.丈(q)||!(G::乁(q)&丁).is_empty()}fn 估(&self,一:F)->G{self.丁[一]|self.丁[一].且()}fn 仕(&self)->G{let l=self;let 丅=l.丅[0]|l.丅[1];let
儥=G::q(U[0])|G::q(U[1]);l.map.世.专(丅|l.丼|l.乢|儥)}fn 乓(&mut self,丗:L)->M{let l=self;if l.丝.is_some(){return false;}let 一=l.両;let 仔=match 丗{L::亐{七,x,y}=>l.冂(一,七,x,y),L::亢{严,x,y}=>l.儽(一,严,x,y),L::亱{x,y}=>l.何(一,true,x,y),L::亗{x,y}=>l.何(一,false,x,y),};let
Some(仔)=仔 else{return false;};match 仔{亇::侌=>{}亇::例(q)if l.付=>{l.丁[一]=倠(l.丁[一],l.不[一],q);}亇::佊(q)if l.付=>{l.丁[一]=倠(l.丁[一],l.不[一],q);let 丠=l.丁[1-一];l.丁[1-一]=if!丠.丈(q){丠}else
if q!=U[1-一]&&儬(丠,q){丠.专(G::q(q))}else{些(l.不[1-一],U[1-一])};}亇::例(_)=>l.丁[一]=些(l.不[一],U[一]),亇::佊(_)=>{l.丁=[些(l.不[0],U[0]),些(l.不[1],U[1])];}}debug_assert!(!l.付||l.丁==[些(l.不[0],U[0]),些(l.不[1],U[1])]);if
matches!(仔,亇::佊(_)){l.倅();}else{l.倄(一);}if!l.不[0].丈(U[0]){l.丝=Some(乞::亊(1));}else if!l.不[1].丈(U[1]){l.丝=Some(乞::亊(0));}true}fn 侸(&mut self,丛:G){let l=self;l.丅[0]=l.丅[0].专(丛);l.丅[1]=l.丅[1].专(丛);for
七 in&mut l.七{*七=七.专(丛);}l.享=l.享.专(丛);}fn 偢(&mut self,一:F,q:F)->亇{let l=self;if(l.丅[0]|l.丅[1]).丈(q){l.侸(G::q(q));}debug_assert!(!l.享.丈(q));l.丼.clear(q);l.乢.clear(q);let
乌=1-一;if l.不[乌].丈(q){l.不[乌].clear(q);l.不[一].並(q);亇::佊(q)}else if l.不[一].丈(q){亇::侌}else{l.不[一].並(q);亇::例(q)}}fn 冂(&mut self,一:F,七:J,x:J,y:J)->O<亇>{let l=self;if
七==0||七>l.串.亪(){return None;}let q=l.仾(x,y)?;let 下=10*C::from(七);if l.上[一]<下||!l.倴(一,q)||!l.佖(一,七,q){return None;}let 仔=l.偢(一,q);l.倾(一,七,q,l.仙);l.仙=l.仙.saturating_add(1);l.上[一]-=下;Some(仔)}fn
倾(&mut self,一:F,七:J,q:F,严:Z){self.丅[一].並(q);self.七[F::from(七)-1].並(q);self.仡[q]=严;}fn 儽(&mut self,一:F,严:Z,x:J,y:J)->O<亇>{let l=self;let 丕=l.仾(x,y)?;let
丒=l.候(一,严)?;if!l.享.丈(丒){return None;}let 七=l.侫(丒);let 乁=l.map.且[一][丒];if 乁.contains(&(丕 as J))&&!l.佖(一,七,丕){return None;}let mut 丑=l.map.乖(丒,丕);let mut
伧=None;for&丄 in 乁.iter().take_while(|&&丄|丄!=亙){let 丄=F::from(丄);let 乖=l.map.乖(丄,丕);if 乖<丑&&l.佖(一,七,丄){丑=乖;伧=Some(丄);}}let 伧=伧?;let 仔=l.偢(一,伧);l.丅[一].clear(丒);l.七[F::from(七)-1].clear(丒);l.享.clear(丒);l.倾(一,七,伧,严);Some(仔)}fn
何(&mut self,一:F,丼:M,x:J,y:J)->O<亇>{let l=self;let 侓=if 丼{l.串.佑()}else{l.串.伟()};let q=l.仾(x,y)?;let 兇=l.map.丩.丈(q);if!侓||l.上[一]<亰||兇!=丼||!l.不[一].丈(q)||!l.倴(一,q)||!l.仕().丈(q){return
None;}if 丼{l.丼.並(q);}else{l.乢.並(q);}l.上[一]-=亰;Some(亇::侌)}}const 傪:C=1000000000;const 侇:C=0;const 傳:C=1;const 僟:C=2;impl I{fn read(伈:&str,与:&str,串:亘,乄:Z,)->Result<I,乥>{let
mut 丩=K::new();let mut 之=伈.lines();let 丱=依(&mut 之,"mine spot count")?;for _ in 0..丱{let[x,y]=仈(伏(&mut 之,"a mine spot")?,"a mine spot")?;丩.push((佚(x)?,佚(y)?));}倕(之,"the initial input")?;let
mut 之=与.lines();let mut 侦=[0i64;4];for(丐,乮)in 侦.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[侱]=仈(伏(&mut 之,乮)?,乮)?;if 侱.abs()>傪{return
Err(format!("{}: {} is out of range",乮,侱));}*丐=侱;}let mut 乶=G::T;let mut 丛=[G::T;2];let mut 丁=[G::T;2];for y in 0..Y{let 仝=伏(&mut 之,"a map row")?.trim();if
仝.len()!=Y{return Err(format!("map row {y} is not {} characters: {:?}",Y,仝));}for(x,伻)in 仝.bytes().enumerate(){let q=y*Y+x;match 伻{b'#'=>乶.並(q),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let
亀=F::from(伻==b'X'||伻==b'x');丛[亀].並(q);if 伻.is_ascii_uppercase(){丁[亀].並(q);}}_=>{return Err(format!("map row {y} has {:?} at {x}",伻 as char))}}}}let 僶=依(&mut
之,"building count")?;let mut 云=K::new();for _ in 0..僶{let 仈=仈(伏(&mut 之,"a building")?,"a building")?;云.push(仈);}let 俈=依(&mut 之,"unit count")?;let mut 丅=K::new();for
_ in 0..俈{let 仈=仈(伏(&mut 之,"a unit")?,"a unit")?;丅.push(仈);}倕(之,"the turn's input")?;let 倹=云.iter().find(|俻|俻[0]==0&&俻[1]==侇).ok_or("the bot's own HQ is not among the buildings")?;let
倦=侘(倹[2],倹[3],乶)?;let 一=U.iter().position(|&伇|伇==倦).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",倦))?;let mut 偔=G::T;for(x,y)in 丩{if
乶.丈(y*Y+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}偔.並(y*Y+x);}let 侏=|亀:F|if 亀==0{一}else{1-一};let mut j=I{map:亾::全(乶,偔),串,不:[G::T;2],丁:[G::T;2],丼:G::T,乢:G::T,丅:[G::T;2],七:[G::T;3],享:G::T,仡:[0;Q],上:[0;2],丣:[0;2],両:一,乄,仙:1,丝:None,付:false,伭:[false;2],};for
亀 in 0..2{let 亭=侏(亀);j.不[亭]=丛[亀];j.丁[亭]=丁[亀];j.上[亭]=侦[2*亀];j.丣[亭]=侦[2*亀+1];}let mut 倶=G::T;for[亭,二,x,y]in 云{let 亀=偅(亭)?;let q=侘(x,y,乶)?;if!丛[亀].丈(q){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 倶.丈(q){return Err(format!("two buildings at ({x}, {y})"));}倶.並(q);match 二{侇 if q==U[侏(亀)]=>{}侇=>{return
Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}傳=>j.丼.並(q),僟=>j.乢.並(q),_=>return Err(format!("unknown building type {}",二)),}}let mut 丽=G::T;let
mut 佧=0u32;for[亭,严,七,x,y]in 丅{let 亀=偅(亭)?;let q=侘(x,y,乶)?;if!丛[亀].丈(q){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if 丽.丈(q){return
Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&七){return Err(format!("unit level {} is not 1, 2 or 3",七));}let 严=Z::try_from(严).map_err(|_|format!("unit id {} is out of range",严))?;if
丽.iter().any(|业|j.仡[业]==严){return Err(format!("two units have id {}",严));}丽.並(q);j.丅[侏(亀)].並(q);j.七[七 as F-1].並(q);j.仡[q]=严;佧=佧.max(严);}if!丽.is_empty(){j.仙=佧.checked_add(1).ok_or_else(||format!("unit id {} is out of range",佧))?;}j.享=j.丅[一];j.付=j.丁==[些(j.不[0],U[0]),些(j.不[1],U[1])];j.伭=[0,1].map(|一|j.
丣[一]==j.佥(一));Ok(j)}}fn 伏<'a>(之:&mut Lines<'a>,乮:&str)->Result<&'a str,乥>{之.next().ok_or_else(||format!("the text ends before {}",乮))}fn 倕(mut 之:Lines<'_>,乮:&str)->Result<(),乥>{match
之.find(|久|!久.trim().is_empty()){Some(久)=>Err(format!("extra text after the end of {}: {:?}",乮,久)),None=>Ok(()),}}fn 仈<const N:F>(久:&str,乮:&str)->Result<[C;N],乥>{let
mut 亼=久.split_whitespace();let mut 代=[0i64;N];for 丐 in&mut 代{let 亡=亼.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",乮,久))?;*丐=亡.parse().map_err(|_|format!("{}: {:?} is not an integer",乮,亡))?;}if
亼.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",乮,久));}Ok(代)}fn 依(之:&mut Lines<'_>,乮:&str)->Result<F,乥>{let[丱]=仈(伏(之,乮)?,乮)?;F::try_from(丱).ok().filter(|&丱|丱<=Q).ok_or_else(||format!("{}: {} is out of range",乮,丱))}fn
佚(丐:C)->Result<F,乥>{F::try_from(丐).ok().filter(|&丐|丐<Y).ok_or_else(||format!("coordinate {} is off the map",丐))}fn 侘(x:C,y:C,乶:G)->Result<F,乥>{let q=佚(y)?*Y+佚(x)?;if
乶.丈(q){return Err(format!("({x}, {y}) is a void cell"));}Ok(q)}fn 偅(亭:C)->Result<F,乥>{match 亭{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",亭)),}}const
傔:C=15;const 債:C=6;const 俬:C=10;const 僉:J=3;const 僘:M=false;const 備:C=0;const fn 佣(一:F)->F{if 一==0{1}else{Q-2}}const fn 俆(乿:M,q:F)->F{if 乿{Q-1-q}else{q}}fn
兼(乿:M,丛:G)->K<F>{let mut 万:K<F> =丛.iter().collect();if 乿{万.reverse();}万}#[derive(Clone,Copy)]struct 丰{乏:C,余:C,倈:J,侧:C,佢:C,倰:C,佳:J,倇:C,倆:C,佐:C,伄:C,伔:C,乑:C,伉:C,仟:C,仃:C,佹:M,佫:M,佣:C,}impl
丰{const fn 乿(&self,一:F)->M{if 一==1{self.佹}else{self.佫}}const 低:丰=丰{乏:3,余:2,倈:12,侧:4,佢:傔,倰:債,佳:僉,倇:2,倆:2,佐:0,伄:0,伔:0,乑:0,伉:0,仟:0,仃:0,佹:僘,佫:false,佣:備,};const
fn 冕(self,伄:C,伔:C,乑:C)->丰{丰{伄,伔,乑,..self}}const fn 冔(self,伉:C,仟:C)->丰{丰{伉,仟,..self}}}fn 佀(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 乲(j:&I,丒:G)->[J;Q]{let mut
乙=[J::MAX;Q];let 世=j.map().世;let mut 也=丒&世;let mut 丽=也;let mut d=0u8;while!也.is_empty(){for q in 也.iter(){乙[q]=d;}let 丄=(也.且()&世).专(丽);丽|=丄;也=丄;d=d.saturating_add(1);}乙}fn
儚(j:&I)->J{let 乙=乲(j,j.丘(0));j.丘(1).iter().map(|q|乙[q]).min().unwrap_or(J::MAX)}struct 仒<'a>{习:&'a 丰,丂:F,丠:[J;Q],伕:[J;Q],举:G,乴:G,丳:G,丩:G,丅:G,}impl 仒<'_>{fn
丹<'a>(j:&I,习:&'a 丰)->仒<'a>{let 丂=j.両();let 丼=乲(j,j.丘(丂));let 丠=乲(j,j.丘(1-丂));let 伕=乲(j,G::q(U[1-丂]));let 举=j.map().世.专(j.丘(0)|j.丘(1));let mut 乴=G::T;for
q in 举.iter(){if 丼[q]<=丠[q]{乴.並(q);}}仒{习,丂,丠,伕,举,乴,丳:j.丘(丂),丩:j.map().丩,丅:j.丅(丂),}}fn 丐(&self,q:F)->C{let l=self;let p=l.习;let 乏=C::from((G::q(q).且()&l.举).count());let
什=p.倈;let 余=C::from(什)-C::from(l.丠[q].min(什));let 伇=if p.侧>0{C::from(l.伕[q].min(30))/p.侧}else{0};let 不=C::from((G::q(q).且()&l.丳).count());let 久=if 不<=1{p.伔}else{0};let
乑=if l.丩.丈(q){p.乑}else{0};let 乑=if q==佣(l.丂)&&l.丩.丈(q){乑+p.佣}else{乑};let 佸=if 乏==0{p.伉}else{0};let 仟=p.仟*(22-C::from(l.伕[q].min(22)));let 仃=p.仃*C::from((G::q(q).且()&l.丅).count());p.乏*乏+p.余*余-伇+p.伄*不-久+乑-佸+仟-仃}fn
丑(&self,丛:G)->O<F>{let 典=self.习.乿(self.丂);丛.iter().max_by_key(|&q|(self.丐(q),伙(俆(典,q))))}fn 供(&mut self,q:F){let l=self;l.举.clear(q);l.乴.clear(q);l.丳.並(q);l.丅.並(q);}}fn
伸(j:&mut I,丗:L,万:&mut Vec<L>)->M{let 俰=j.乓(丗);if 俰{万.push(丗);}俰}fn 东(j:&mut I,丒:F,乜:F,万:&mut Vec<L>)->M{let Some((严,_))=j.仠(丒)else{return false;};let(x,y)=佀(乜);伸(j,L::亢{严,x,y},万)}fn
冉(h:C,k:C)->C{let k=k.clamp(0,(h-1).max(0));k*h-k*(k+1)/2-俬}#[derive(Clone,Copy)]enum 乺{伜,从{丧:J,丅:J},}fn 俇(j:&I,习:&丰,仓:乺)->K<L>{let mut 乚=j.clone();let
mut 与=仒::丹(j,习);let mut 万=K::new();京(&mut 乚,&mut 与,&mut 万);match 仓{乺::伜=>兕(&mut 乚,&mut 与,&mut 万),乺::从{丧,丅}=>{儔(&mut 乚,&mut 与,丧,丅,&mut 万)}}万}fn 京(j:&mut
I,与:&mut 仒<'_>,万:&mut Vec<L>){let 丂=与.丂;let mut 仅:K<F> =K::new();loop{let 乃=j.亂(丂,1);let mut 仰:O<(Z,F)> =None;for 丒 in 兼(与.习.乿(丂),j.亞()){if 仅.contains(&丒){continue;}let
仉=(G::q(丒).且()&与.举&乃).count();if 仉==0{仅.push(丒);}else if 仰.is_none_or(|(n,_)|仉<n){仰=Some((仉,丒));}}let Some((_,丒))=仰 else{break;};与.丅.clear(丒);match 与.丑(G::q(丒).且()&与.举&乃){Some(乜)if
东(j,丒,乜,万)=>与.供(乜),_=>{与.丅.並(丒);仅.push(丒);}}}for 丒 in 仅{if!j.亞().丈(丒){continue;}let 丕=[与.乴,与.举].into_iter().find_map(|丛|{丛.iter().min_by_key(|&q|{(j.map().乖(丒,q),俆(与.习.乿(丂),q),)})});if
let Some(丕)=丕{东(j,丒,丕,万);}}}fn 兕(j:&mut I,与:&mut 仒<'_>,万:&mut Vec<L>){let 丂=与.丂;let p=与.习;let h=(p.佢-C::from(j.乄())).max(p.倰);let 兽=(C::from(儚(j))-p.倇).max(0)/p.倆.max(1)+p.佐;loop{let
上=j.上(丂);let 丅=j.俈(丂)as C;let 仳=C::from(与.乴.count());let q=与.丑(j.估(丂)&与.举&j.亂(丂,1));let 偨=冉(h,(仳/(丅+1)).min(兽));let 倀=q.is_some()&&上>=俬&&偨>0;let 倱=4*h-亰;let
乑=倲(j,与);let 僻=乑.is_some()&&上>=亰&&倱>0;if 僻&&(!倀||倱>=偨){let(x,y)=佀(乑.unwrap_or_default());if 伸(j,L::亱{x,y},万){continue;}break;}let Some(q)=q.filter(|_|倀)else{break;};let(x,y)=佀(q);if!伸(j,L::亐{七:1,x,y},万){break;}与.供(q);}}fn
倲(j:&I,与:&仒<'_>)->O<F>{let 丂=与.丂;(j.map().丩&j.丁(丂)&j.仕()).iter().filter(|&乑|与.丠[乑]>与.习.佳).min_by_key(|&乑|{(j.map().乖(U[丂],乑),俆(与.习.乿(丂),乑),)})}fn 儔(j:&mut
I,与:&mut 仒<'_>,丧:J,丅:J,万:&mut Vec<L>,){let 丂=与.丂;for _ in 0..丧{let Some(乑)=倲(j,与)else{break;};let(x,y)=佀(乑);if!伸(j,L::亱{x,y},万){break;}}for _ in 0..丅{let
Some(q)=与.丑(j.估(丂)&与.举&j.亂(丂,1))else{break;};let(x,y)=佀(q);if!伸(j,L::亐{七:1,x,y},万){break;}与.供(q);}}fn 亟(j:&I)->M{if j.丝().is_some(){return false;}let 丂=j.両();let
上=j.上(丂);let 丵=仹::丹(j,丂,true);j.丘(1-丂).iter().any(|q|丵.下[q]<=上)}#[derive(Clone,Copy)]struct 义{亅:J,仓:乺,}const 俌:J=J::MAX;const 偸:[乺;8]=[乺::伜,乺::从{丧:0,丅:0},乺::从{丧:0,丅:1},乺::从{丧:0,丅:2},乺::从{丧:0,丅:俌,},乺::从{丧:1,丅:0},乺::从{丧:1,丅:1},乺::从{丧:1,丅:俌,},];struct
俒<'a>{丷:&'a[丰],伯:丰,乫:义,仄:O<九>,兤:伝,}impl 俒<'_>{fn 习(&self,东:义)->&丰{&self.丷[F::from(东.亅)%self.丷.len()]}fn 丆(&self,j:&I,东:义)->K<L>{俇(j,self.习(东),东.仓)}}fn
侺(j:&I,丂:F)->P{let mut hash:P=0xcbf29ce484222325;let mut 侮=|亡:P|hash=(hash^亡).wrapping_mul(0x0100000001b3);for(兹,乱)in[j.丘(丂),j.丅(丂),j.丧()].into_iter().enumerate(){for
q in 乱.iter(){侮(((兹 as P)<<8)|q as P);}侮(0xff);}侮(j.上(丂)as P);hash}enum 仑{任{乭:F,了:F,丿:仐,佲:Z,},}enum 仧{俤,俎,}struct 亁{亮:仑,丷:K<丰>,伯:丰,丌:K<义>,你:K<P>,休:F,两:Z,伽:仧,伶:M,}impl
亁{fn 丹(亮:仑,丷:K<丰>,伯:丰)->亁{亁{亮,丷,伯,丌:K::new(),你:K::new(),休:0,两:0,伽:仧::俤,伶:false,}}fn 冖(mut self,伽:仧)->亁{self.伽=伽;self}fn 兓(&mut self,j:&I)->M{let l=self;let
八=matches!(l.亮,仑::任{..});let 兔=!八&&l.两>0&&l.休>=l.你.len();if!l.伶&&(兔||亟(j)){l.伶=true;}!l.伶}fn 丢(&mut self){self.伶=true;}fn 与(&mut self,j:&I,仄:O<九>)->K<L>{let
l=self;if l.两==0&&matches!(l.亮,仑::任{..}){let 丂=j.両();let 僪=match l.伽{仧::俤=>false,仧::俎=>丂==1,};if 僪{let 乿=儼(j,丂);for 习 in l.丷.iter_mut(){if 丂==1{习.佹=乿;}else{习.佫=乿;}}}}let
倎=俒{丷:&l.丷,伯:l.伯,乫:义{亅:0,仓:乺::伜,},仄,兤:伝::偾,};let 丂=j.両();let 先=l.你.get(l.休)==Some(&侺(j,丂));let 儓=matches!(l.亮,仑::任{佲,..}if 佲>0&&j.乄()>=佲);if!先||儓{let first=l.两==0;l.丌=match
l.亮{仑::任{乭,了,丿,..}=>{let 丿=&丿;let 乫=僇;let mut 丟=丌(j,&l.丷,乫,乭,了,仄,丿,);丟.resize(乭,乫);丟}};l.你=match l.亮{仑::任{..}=>公(j,&l.丷,&l.丌),};l.休=0;l.两+=1;}let 东=l.丌.get(l.休).copied().unwrap_or(倎.乫);l.休+=1;倎.丆(j,东)}}fn
公(j:&I,丷:&[丰],丌:&[义])->K<P>{let 丂=j.両();let mut 倩=K::with_capacity(丌.len());let mut 亯=j.clone();for&东 in 丌{if 亯.丝().is_some(){break;}倩.push(侺(&亯,丂));亯=侐(&亯,&丆(&亯,丷,东));}倩}const
僠:C=3;struct 伝{乭:C,}impl 伝{const 偾:伝=伝{乭:僠};}fn 丟(j:&I,丒:G)->[J;Q]{let 世=j.map().世;let mut 乙=[J::MAX;Q];let mut 也=丒&世;let mut 丽=也;let mut d=0u8;while!也.is_empty(){for
q in 也.iter(){乙[q]=d;}let 丄=(也.且()&世).专(丽);丽|=丄;也=丄;d=d.saturating_add(1);}乙}fn 册(j:&I,一:F)->C{let 丳=丟(j,j.丁(一));let 丠=丟(j,j.丁(1-一));j.map().世.iter().map(|q|match
丳[q].cmp(&丠[q]){_ if 丳[q]==J::MAX=>0,俋=>2,俉=>1,俊=>0,}).sum()}const 僊:[丰;27]=丷();const 僇:义=义{亅:16,仓:乺::伜,};const fn 丷()->[丰;27]{let 伄=[0,2,4];let 伔=[0,3,6];let
仟=[0,1,2];let mut 万=[丰::低;27];let mut i=0;while i<27{let(g,t,w)=(i/9,(i/3)%3,i%3);let 伉=if g>0||t>0{4}else{0};万[i]=丰::低.冕(伄[g],伔[t],0).冔(伉,仟[w]);i+=1;}万}#[derive(Default)]struct
侍{丛:C,丣:C,上:C,乳:C,丫:C,伾:C,丵:C,仴:C,}#[derive(Clone,Copy)]struct 仐{丛:C,丣:C,上:C,丫:C,乳:C,伾:C,丵:C,仴:C,书:C,侖:M,乍:亏,}#[derive(Clone,Copy,PartialEq)]enum 亏{俟,俑(侄),侅{什:C},仦(仦),俍,}fn
兾(j:&I,一:F)->[J;Q]{let 丳=乲(j,G::q(U[一]));let 丠=乲(j,G::q(U[1-一]));let mut 亦=G::T;let mut 乴=G::T;for c in j.map().世.iter(){if 丳[c]==J::MAX||丠[c]==J::MAX{continue;}if
丳[c]==丠[c]{亦.並(c);}if 丳[c]<=丠[c]{乴.並(c);}}let d=乲(j,亦);let mut 万=[J::MAX;Q];for c in 乴.iter(){万[c]=d[c];}万}fn 僲(j:&I,一:F,亦:&[J;Q])->C{let d=乲(j,j.丁(一));(0..Q).filter(|&c|亦[c]!=J::MAX&&d[c]!=J::MAX).map(|c|match
d[c].cmp(&亦[c]){俋=>2,俉=>1,俊=>0,}).sum()}#[derive(Clone,Copy,PartialEq)]enum 仦{僀,}impl 仦{fn 令(self,a:C,b:C,d:C)->C{let 仱=(a-b).abs()/2;match self{仦::僀=>a.min(d/2),}}}fn
儗(j:&I,一:F,価:仦)->[C;Q]{let 丳=乲(j,G::q(U[一]));let 丠=乲(j,G::q(U[1-一]));let d=C::from(丳[U[1-一]]);let mut 万=[0;Q];for c in 0..Q{if 丳[c]!=J::MAX&&丠[c]!=J::MAX{万[c]=価.令(C::from(丳[c]),C::from(丠[c]),d);}}万}#[derive(Clone,Copy,PartialEq)]enum
侄{僙(C),}impl 侄{fn 令(self,仱:C)->C{match self{侄::僙(乹)=>(乹-仱).max(0).pow(2),}}}type 佈=[C;4];fn 入(j:&I,一:F)->[C;Q]{struct 俔{丁:G,伨:[佁;Q],仗:[佁;Q],介:[C;Q],丫:[C;Q],佼:佁,}fn
使(d:&mut 俔,v:F){d.佼+=1;d.伨[v]=d.佼;d.仗[v]=d.佼;d.介[v]=1;for w in(G::q(v).且()&d.丁).iter(){if d.伨[w]==0{使(d,w);d.介[v]+=d.介[w];d.仗[v]=d.仗[v].min(d.仗[w]);if
d.仗[w]>=d.伨[v]{d.丫[v]+=d.介[w];}}else{d.仗[v]=d.仗[v].min(d.伨[w]);}}}let mut d=俔{丁:j.丁(一),伨:[0;Q],仗:[0;Q],介:[0;Q],丫:[0;Q],佼:0,};let 乆=U[一];if d.丁.丈(乆){使(&mut
d,乆);}d.丫[乆]=0;d.丫}fn 內(j:&I,一:F)->侍{let 丁=j.丁(一);let 丫=入(j,一);let 伕=乲(j,G::q(U[1-一]));let mut 万=侍{丛:C::from(丁.count()),丣:j.丣(一),上:j.上(一),丵:C::MAX,仴:册(j,一)/2,..侍::default()};for
q in 丁.iter(){if 丫[q]>0{万.乳+=1;万.丫=万.丫.max(丫[q]);}if q!=U[一]&&(G::q(q).且()&丁).count()<=1{万.伾+=1;}万.丵=万.丵.min(C::from(伕[q]));}万}fn 冋(j:&I,一:F,丿:&仐,伮:G)->C{let
伬=C::from((j.丘(一)&伮).count());let s=內(j,一);let o=丿;o.丛*s.丛+o.丣*s.丣+o.上*s.上-o.丫*s.丫-o.乳*s.乳-o.伾*s.伾-o.丵*s.丵.min(30)+o.仴*s.仴+o.书*伬}fn 佪(j:&I)->G{伞::伴(j).佪()}fn
儹(j:&I)->G{let 丳=乲(j,G::q(U[0]));let 丠=乲(j,G::q(U[1]));let mut 乼=G::T;for c in j.map().世.iter(){if 丳[c]!=J::MAX&&丠[c]!=J::MAX&&丳[c].abs_diff(丠[c])<=2{乼.並(c);}}乼}fn
仲(j:&I)->[C;Q]{let a=乲(j,G::q(U[0]));let b=乲(j,G::q(U[1]));let mut 万=[C::MAX;Q];for c in 0..Q{if a[c]!=J::MAX&&b[c]!=J::MAX{万[c]=C::from(a[c].abs_diff(b[c]))/2;}}万}#[derive(Clone,Copy)]struct
份{书:G,乼:G,亅:[C;Q],仲:[C;Q],也:G,亦:[J;Q],}impl 份{fn 伴(j:&I,丿:&仐)->份{let 倬=matches!(丿.乍,亏::俟);let mut 亅=[0;Q];if let 亏::俑(儅)=丿.乍{for(w,仱)in 亅.iter_mut().zip(仲(j)){*w=if
仱==C::MAX{0}else{儅.令(仱)};}}if let 亏::仦(価)=丿.乍{亅=儗(j,j.両(),価);}let(兜,也)=match 丿.乍{亏::侅{..}=>{let r=仲(j);let mut f=G::T;for(c,&仱)in r.iter().enumerate(){if
仱==0{f.並(c);}}(r,f)}_=>([C::MAX;Q],G::T),};份{亅,仲:兜,也,亦:if 丿.乍==亏::俍{兾(j,j.両())}else{[J::MAX;Q]},书:if 丿.书!=0||倬{伞::伴(j).佪()}else{G::T},乼:if 倬{儹(j)}else{G::T},}}}fn
伊(j:&I,一:F,丿:&仐,乤:份)->佈{let 伓=冋(j,一,丿,乤.书);match 丿.乍{亏::俑(_)|亏::仦(_)=>{let 丁=j.丁(一);let 冒:C=丁.iter().map(|c|乤.亅[c]).sum();[C::from(丁.count()),冒,伓,0]}亏::侅{什}=>{let
丁=j.丁(一);let d=乲(j,丁);let 儖:C=乤.也.iter().map(|c|C::from(d[c]).min(什)).sum();[C::from(丁.count()),-儖,伓,0]}亏::俍=>[C::from(j.丁(一).count()),僲(j,一,&乤.亦),伓,0,],亏::俟=>{let
丘=j.丘(一);let 书=C::from((丘&乤.书).count());let 乼=C::from((丘&乤.乼).count());match 丿.乍{_=>[C::from(j.丁(一).count()),书,乼,伓],}}}}fn 侐(j:&I,丆:&[L])->I{let mut 丄=j.clone();丄.侳(丆);if
丄.丝().is_none(){丄.侳(&[]);}丄}fn 丆(j:&I,丷:&[丰],东:义)->K<L>{俇(j,&丷[F::from(东.亅)%丷.len()],东.仓,)}fn 倿(j:&I,丷:&[丰],丌:&[义],乫:义,乭:F,)->I{let mut 亯=j.clone();for
与 in 0..乭{if 亯.丝().is_some(){break;}let 东=丌.get(与).copied().unwrap_or(乫);亯=侐(&亯,&丆(&亯,丷,东));}亯}fn 关(j:&I,丷:&[丰],侖:M)->K<(义,K<L>)>{let mut 万:K<(义,K<L>)>
=K::new();for 亅 in 0..丷.len().min(F::from(J::MAX)){for&仓 in&偸{let 东=义{亅:亅 as J,仓,};let c=丆(j,丷,东);if!万.iter().any(|(_,业)|*业==c){万.push((东,c));}}}万}fn 僰(j:&I,丷:&[丰],乫:义,乭:F,了:F,仄:O<九>,丿:&仐,)->K<义>{let
丂=j.両();let 伵=||仄.is_some_and(|t|九::now()>=t);let 乤=份::伴(j,丿);let 亻=|丌:&[义]|伊(&倿(j,丷,丌,乫,乭),丂,丿,乤);let mut 丑:(佈,K<义>)=(亻(&[]),K::new());let mut 也:K<(I,K<义>)>
=vec![(j.clone(),K::new())];for 儈 in 0..乭{let mut 仁:K<(佈,I,K<义>)> =K::new();let mut 丽:HashMap<P,F> =HashMap::new();for(倵,丌)in&也{if 伵(){break;}for(东,c)in
关(倵,丷,丿.侖){let 丄=侐(倵,&c);let mut 侚=丌.clone();侚.push(东);let v=伊(&丄,丂,丿,乤);let 伊=侺(&丄,丂);match 丽.get(&伊){Some(&丮)if 仁[丮].0>=v=>{}Some(&丮)=>仁[丮]=(v,丄,侚),None=>{丽.insert(伊,仁.len());仁.push((v,丄,侚));}}}}if
仁.is_empty(){break;}仁.sort_by(|a,b|b.0 .cmp(&a.0));仁.truncate(了);let 仆=儈+1==乭||伵();for(i,(_,_,丌))in 仁.iter().take(if 仆{了}else{1}).enumerate(){if i>0&&伵(){break;}let
v=亻(丌);if v>丑.0{丑=(v,丌.clone());}}if 仆{break;}也=仁.into_iter().map(|(_,s,p)|(s,p)).collect();}丑.1}fn 丌(j:&I,丷:&[丰],乫:义,乭:F,儷:F,仄:O<九>,丿:&仐,)->K<义>{let 丂=j.両();let
乤=份::伴(j,丿);let 亻=|丌:&[义]|伊(&倿(j,丷,丌,乫,乭),丂,丿,乤);let mut 丑:(佈,K<义>)=(亻(&[]),K::new());let mut 了=2;loop{let 丯=僰(j,丷,乫,乭,了,仄,丿);let v=亻(&丯);if v>丑.0{丑=(v,丯);}let
伵=仄.is_some_and(|t|九::now()>=t);if 伵||(仄.is_none()&&了>=儷){break;}了*=2;}丑.1}const 僑:Z=7;fn 债(一:F,乿:M)->丰{丰{佳:J::MAX,仃:2,佢:18,佐:0,佹:乿&&一==1,佫:乿&&一==0,..丰::低}}fn
偈(j:&I,丂:F,乿:M)->C{let mut j=j.clone();let 丼=债(丂,乿);let 丠=债(1-丂,false);loop{if j.丝().is_some()||j.乄()>=僑||亟(&j){break;}let 习=if j.両()==丂{&丼}else{&丠};let
丆=俇(&j,习,乺::伜);j.侳(&丆);}let 丳=乲(&j,j.丁(丂));let 业=乲(&j,j.丁(1-丂));let mut 仯=0;for c in j.map().世.iter(){match 丳[c].cmp(&业[c]){俋=>仯+=1,俊=>仯-=1,俉=>{}}}仯}fn
儼(j:&I,丂:F)->M{偈(j,丂,true)>=偈(j,丂,false)}const 傓:F=4+12;fn 乭(侨:impl BufRead,mut 佮:impl Write,mut 侔:impl FnMut(&str,&str,Z,九)->乥,)->Result<(),乥>{let mut
之=俠{偄:侨};let Some(first)=之.久()?else{return Ok(());};let mut 伈=format!("{first}\n");之.take(丱(&first,"mine spot count")?,&mut 伈)?;let mut 与=0;loop{let Some(first)=之.久()?else{return
Ok(());};let 乒=九::now();与+=1;let mut 亠=format!("{first}\n");之.take(傓-1,&mut 亠)?;for 乮 in["building count","unit count"]{let 久=之.偆()?;let n=丱(&久,乮)?;亠.push_str(&久);亠.push('\n');之.take(n,&mut
亠)?;}let 侔=侔(&伈,&亠,与,乒);writeln!(佮,"{}",侔).and_then(|()|佮.flush()).map_err(|仫|format!("turn {}: cannot write the answer: {}",与,仫))?;}}struct 俠<R>{偄:R,}impl<R:BufRead>俠<R>{fn
久(&mut self)->Result<O<乥>,乥>{let mut 久=乥::new();match self.偄.read_line(&mut 久){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(久.trim_end_matches(['\r','\n']).to_string())),Err(仫)=>Err(format!("cannot read input: {}",仫)),}}fn
偆(&mut self)->Result<乥,乥>{self.久()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:F,亠:&mut String)->Result<(),乥>{for
_ in 0..n{亠.push_str(&self.偆()?);亠.push('\n');}Ok(())}}fn 丱(久:&str,乮:&str)->Result<F,乥>{match 久.trim().parse::<F>(){Ok(n)if n<=傩=>Ok(n),_=>Err(format!("bad {} {:?}",乮,久)),}}const
傩:F=144;const 僛:C=3;const 傛:C=2;const 傭:F=16;fn 兑(j:&I,万:&mut Vec<L>){let 一=j.両();let mut 亮=俧{s:j.clone(),一,乇:1-一,丕:U[1-一],佡:U[一],与:j.乄(),万,};亮.伹();}struct
俧<'a>{s:I,一:F,乇:F,丕:F,佡:F,与:Z,万:&'a mut Vec<L>,}fn 侀(q:F)->(J,J){((q%Y)as J,(q/Y)as J)}fn 侯(严:Z,q:F)->L{let(x,y)=侀(q);L::亢{严,x,y}}fn 健(七:J,q:F)->L{let(x,y)=侀(q);L::亐{七,x,y}}impl
俧<'_>{fn 伹(&mut self){let l=self;if l.他(){return;}l.京();if l.他(){return;}l.云();l.冄();}fn 乙(&self,丒:F,乜:F)->C{C::from(self.s.map().乖(丒,乜))}fn 乓(&mut self,丗:L)->M{let
乧=self.s.乓(丗);if 乧{self.万.push(丗);}乧}fn 伖(&self,主:&I)->M{主.丝()==Some(乞::亊(self.一))}fn 他(&mut self)->M{let l=self;if l.s.丝().is_some(){return false;}for
q in l.s.亞().iter(){if l.乙(q,l.丕)!=1{continue;}let Some((严,_))=l.s.仠(q)else{continue;};let 丗=侯(严,l.丕);let mut 主=l.s.clone();if 主.乓(丗)&&l.伖(&主){return l.乓(丗);}}let
Some(乔)=l.僽()else{return false;};let mut 主=l.s.clone();if!乔.iter().all(|&丗|主.乓(丗))||!l.伖(&主){return false;}for 丗 in 乔{l.乓(丗);}true}fn 僽(&self)->O<K<L>>{if
self.兌(){debug_assert!(self.偍().is_none());return None;}self.偍()}fn 兌(&self)->M{let l=self;let 上=l.s.上(l.一);let mut 丬=l.s.丁(l.一);let mut 丟=0;while!丬.丈(l.丕){丟+=1;let
倡=丬|丬.且();if 10*丟>上||倡==丬{return true;}丬=倡;}false}fn 偍(&self)->O<K<L>>{let l=self;const 俗:C=C::MAX;let 乾=l.s.串().亪();let 乃:K<G> =(1..=乾).map(|七|l.s.亂(l.一,七)).collect();let
仪=|q:F|{乃.iter().position(|乱|乱.丈(q)).map(|三|(三 as J+1,10*(三 as C+1)))};let 丁=l.s.丁(l.一);let mut 下=[俗;Q];let mut 乂=[F::MAX;Q];let mut 乧=[false;Q];for q
in 丁.iter(){下[q]=0;}loop{let mut 丄:O<F> =None;for q in 0..Q{if!乧[q]&&下[q]<俗&&丄.is_none_or(|n|下[q]<下[n]){丄=Some(q);}}let Some(q)=丄 else{break;};if 下[q]>l.s.上(l.一){break;}乧[q]=true;if
q==l.丕{break;}for&乁 in&l.s.map().且[0][q]{if 乁==亙{break;}let 乁=F::from(乁);if 乧[乁]||丁.丈(乁){continue;}let Some((_,人))=仪(乁)else{continue;};if 下[q]+人<下[乁]{下[乁]=下[q]+人;乂[乁]=q;}}}if
下[l.丕]>l.s.上(l.一){return None;}let mut 乔=K::new();let mut q=l.丕;while!丁.丈(q){let(七,_)=仪(q)?;乔.push(健(七,q));q=乂[q];}乔.reverse();Some(乔)}fn 亶(&self,中:&I)->C{let(丂,仞)=(self.一,self.乇);let
乂=&self.s;let 丱=|乱:G|C::from(乱.count());let 不=丱(中.丘(丂))-丱(乂.丘(丂));let 佺=丱(乂.丘(仞))-丱(中.丘(仞));let 儵=丱(乂.丁(仞))-丱(中.丁(仞));let 佦=乂.伎(仞)-中.伎(仞);let 丧=丱(乂.丧()&乂.丘(仞))-丱(中.丧()&中.丘(仞));12*不+20*佺+8*(儵-佺).max(0)+5*佦+25*丧}fn
偕(&self,q:F)->C{let l=self;let 乑=l.s.map().丩.丈(q);if 乑&&l.s.串().佑()&&!l.s.丘(l.一).丈(q){20}else{0}}fn 倖(&self,丏:C)->M{let l=self;l.s.丅(l.乇).iter().any(|q|l.乙(q,l.佡)<=丏)}fn
京(&mut self){let l=self;let mut 丅:K<(C,F)> =l.s.亞().iter().map(|q|(l.乙(q,l.丕),q)).collect();丅.sort_unstable();for(亷,q)in 丅{if l.s.丝().is_some(){return;}let
Some((严,七))=l.s.仠(q)else{continue;};let 乃=l.s.亂(l.一,七);let 乁=l.s.map().且[l.一][q];let mut 丑:O<(C,F)> =None;for&丄 in 乁.iter().take_while(|&&丄|丄!=亙){let 丄=F::from(丄);if!乃.丈(丄){continue;}let
mut 主=l.s.clone();if!主.乓(侯(严,丄)){continue;}let 丐=if l.伖(&主){100000}else{l.亶(&主)+10*(亷-l.乙(丄,l.丕))+l.偕(丄)};if 丑.is_none_or(|(乹,_)|丐>乹){丑=Some((丐,丄));}}if
let Some((丐,丄))=丑{if 丐>0{l.乓(侯(严,丄));}}}}fn 云(&mut self){let l=self;if l.s.丝().is_some(){return;}if l.倖(僛){l.冀();}else{l.丧();}}fn 冀(&mut self){let l=self;if!l.s.串().伟()||l.s.上(l.一)<亰{return;}let
乁=l.s.map().且[l.一][l.佡];let 丛:K<F> =乁.iter().take_while(|&&q|q!=亙).map(|&q|F::from(q)).collect();let 丼=l.s.丘(l.一);if 丛.iter().any(|&q|丼.丈(q)&&l.s.乣().丈(q)){return;}for
q in 丛{let(x,y)=侀(q);if l.乓(L::亗{x,y}){return;}}}fn 丧(&mut self){let l=self;if!l.s.串().佑(){return;}while l.s.上(l.一)>=亰{let 举=l.s.map().丩&l.s.丘(l.一)&l.s.丁(l.一)&l.s.仕();let
Some(q)=举.iter().min_by_key(|&q|(l.乙(q,l.佡),q))else{return;};let(x,y)=侀(q);if!l.乓(L::亱{x,y}){return;}}}fn 冄(&mut self){let l=self;let 假=if l.与<=3{0}else{5};for
_ in 0..傭{if l.s.丝().is_some(){return;}let 上=l.s.上(l.一);if 上<10{return;}let 儨=l.倖(傛);let 丬=l.s.估(l.一);let mut 丑:O<(C,L)> =None;let mut 侼:O<(C,L)> =None;let
mut 俸=G::T;for 七 in 1..=l.s.串().亪(){let 乃=l.s.亂(l.一,七);let 仉=(丬&乃).专(俸);俸=乃;let 人=10*C::from(七);if 人>上{continue;}for q in 仉.iter(){let 丗=健(七,q);let mut
主=l.s.clone();if!主.乓(丗){continue;}let 丸=主.上(l.一);let 丣=主.丣(l.一);let 佦=l.s.伎(l.乇)-主.伎(l.乇);let 僨=if 佦>0&&儨{丸+丣>=0}else{丣>=0&&(丸>=假||佦>0)};if!僨{continue;}let
亶=l.亶(&主);let 丐=亶+l.偕(q)-6*l.乙(q,l.丕)-10*(C::from(七)-1);if 亶>0{if 丑.is_none_or(|(乹,_)|丐>乹){丑=Some((丐,丗));}}else if 丣>=3&&丸>=假+10&&七==1{if 侼.is_none_or(|(乹,_)|丐>乹){侼=Some((丐,丗));}}}}let
Some((_,丗))=丑.or(侼)else{return;};if!l.乓(丗){return;}}}}fn 償(j:&I,万:&mut Vec<L>){万.clear();兑(j,万);}const 乯:C=C::MAX;const 催:F=8;struct 仹{下:[C;Q],乂:[J;Q],}fn
佛(j:&I,一:F,京:M,丕:F)->C{倉(j,一,于(j,一,京),丕)}fn 倉(j:&I,一:F,于:G,丕:F)->C{let mut 下=乯;伂(j,一,于,|东,丹|{if 丹.丈(丕){下=10*东 as C;}下!=乯});下}fn 倊(j:&I,一:F,于:G,丕:F,丏:C,)->C{let
mut 下=乯;伂(j,一,于,|东,丹|{if 10*东 as C>丏{return true;}if 丹.丈(丕){下=10*东 as C;}下!=乯});下}fn 兖(j:&I,一:F,于:G,个:C,丕:F,丏:C,)->(G,C){let mut 亟=G::T;let mut 下=乯;伂(j,一,于,|东,丹|{let
丮=10*东 as C;if 丮>个&&(丮>丏||下!=乯){return true;}if 丮<=个{亟|=丹;}if 丮<=丏&&下==乯&&丹.丈(丕){下=丮;}下!=乯&&丮+10>个});(亟.专(j.丁(一)),下)}fn 個(j:&I,一:F,京:M,丕:F,丏:C,)->C{倊(j,一,于(j,一,京),丕,丏)}fn
兗(j:&I,一:F,于:G,个:C)->G{let mut 亟=G::T;伂(j,一,于,|东,丹|{if 10*东 as C>个{return true;}亟|=丹;false});亟.专(j.丁(一))}fn 僿(j:&I,一:F,于:G)->[C;Q]{let mut 仩=[乯;Q];伂(j,一,于,|东,丹|{for
q in 丹.iter(){仩[q]=10*东 as C;}false});仩}fn 儘(j:&I,一:F,亓:F,丏:C)->O<F>{const 俞:F=40;if 丏/10>=俞 as C{let 丵=仹::丹(j,一,false);if 丵.下[亓]==乯||丵.下[亓]>丏{return None;}return
丵.path(亓).first().copied();}let mut 倫=[G::T;俞];let mut 丯=None;伂(j,一,G::T,|东,丹|{if 10*东 as C>丏{return true;}倫[东]=丹;if 丹.丈(亓){丯=Some(东);}丯.is_some()});let
mut 丟=丯?;let mut q=亓;while 丟>0{let 人=F::from(倭(j,一,q)?);let 乂=丟.checked_sub(人)?;if 乂==0{return Some(q);}q=(G::乁(q)&倫[乂]).iter().next()?;丟=乂;}None}fn 于(j:&I,一:F,京:M)->G{if
京&&一==j.両(){j.亞()}else{G::T}}fn 伂(j:&I,一:F,于:G,mut 使:impl FnMut(F,G)->M,){let 乾=j.串().亪();let mut 仪=[G::T;3];let mut 亂=[G::T;3];let mut 丽=G::T;let 伤=j.佞(一);for
七 in 1..=乾{let 乱=伤[F::from(七)-1];亂[F::from(七)-1]=乱;仪[F::from(七)-1]=乱.专(丽);丽|=乱;}let mut 乏=[j.丁(一),G::T,G::T,G::T];let 儾=于&j.丅(一);for 七 in 1..=乾{let 养=儾&j.仢(七);乏[0]|=养.且()&亂[F::from(七)-1];}let[mut
乩,mut 佭,mut 佾,mut 促]=乏;let mut 乧=G::T;for 东 in 0..{let 丹=乩.专(乧);if 使(东,丹){return;}乧|=丹;let 丄=丹.且().专(乧);佭|=丄&仪[0];佾|=丄&仪[1];促|=丄&仪[2];(乩,佭,佾,促)=(佭,佾,促,G::T);if
丹.is_empty()&&乩.专(乧).is_empty()&&佭.专(乧).is_empty()&&佾.专(乧).is_empty(){break;}}}impl 仹{fn 丹(j:&I,一:F,京:M)->仹{let 乾=F::from(j.串().亪());let mut 乃=[G::T;3];let
伤=j.佞(一);乃[..乾].copy_from_slice(&伤[..乾]);let 丁=j.丁(一);let 且=&j.map().且[0];let mut 下=[乯;Q];let mut 乂=[亙;Q];let mut 乏=[G::T;4];for q in 丁.iter(){下[q]=0;}乏[0]=丁;if
京&&一==j.両(){for 丒 in j.亞().iter(){let Some(七)=j.冈(丒)else{continue;};let 丟=G::q(丒).且()&乃[F::from(七)-1];for q in 丟.iter(){下[q]=0;}乏[0]|=丟;}}let mut 偏=G::T;let
mut 丸=乏[0].count();let mut 东=0;while 丸>0{let 亷=乏[东%4];乏[东%4]=G::T;for q in 亷.iter(){丸-=1;偏.並(q);for&丄 in&且[q]{if 丄==亙{break;}let 丄=F::from(丄);if 偏.丈(丄)||丁.丈(丄){continue;}let
Some(七)=乃[..乾].iter().position(|乱|乱.丈(丄))else{continue;};let 俅=下[q]+10*(七 as C+1);if 俅<下[丄]{if 下[丄]==乯{丸+=1;}else{乏[(下[丄]/10)as F%4].clear(丄);}乏[(俅/10)as
F%4].並(丄);下[丄]=俅;乂[丄]=q as J;}}}东+=1;}仹{下,乂}}fn path(&self,丕:F)->K<F>{let mut path=K::new();if 丕>=Q||self.下[丕]==乯{return path;}let mut q=丕;while self.乂[q]!=亙{path.push(q);q=F::from(self.乂[q]);}path.reverse();path}}struct
佄{丆:K<L>,下:C,}fn 倭(j:&I,一:F,q:F)->O<J>{(1..=j.串().亪()).find(|&七|j.佖(一,七,q))}fn 兛(乚:&mut I,丂:F,亓:F,个:C,丆:&mut Vec<L>,亄:&mut i64,)->M{loop{if 乚.丝()==Some(乞::亊(丂)){return
true;}if 乚.丘(丂).丈(亓)&&乚.丁(丂).丈(亓){return true;}let Some(q)=儘(乚,丂,亓,个-*亄)else{return false;};let Some(七)=倭(乚,丂,q)else{return false;};let 丗=L::亐{七,x:(q%Y)as
J,y:(q/Y)as J,};if!乚.乓(丗){return false;}*亄+=10*C::from(七);丆.push(丗);}}fn 俵(j:&I,丂:F,儞:&[F],个:C)->O<佄>{let mut 乚=j.clone();let mut 丆=K::new();let mut 亄=0;for&亓
in 儞{if!兛(&mut 乚,丂,亓,个,&mut 丆,&mut 亄){return None;}}(亄<=个).then_some(佄{丆,下:亄,})}fn 内(j:&I,丂:F,丕:F)->C{let 世=j.map().世;let 丘=j.丘(丂)&世;let 佘=|mut 乊:G|loop{let
丄=乊|(乊.且()&丘);if 丄==乊{return 乊;}乊=丄;};let mut 乊=佘(j.丁(丂));let mut 丟=0;while!乊.丈(丕){let 丹=乊.且().专(乊)&世;if 丹.is_empty(){return C::MAX/20;}乊=佘(乊|丹);丟+=1;}丟}fn
侙(j:&I,丕:F,个:C)->O<佄>{if 个<0||j.丝().is_some()||丕>=Q||j.map().乶.丈(丕){return None;}let 丂=j.両();if j.丘(丂).丈(丕)&&j.丁(丂).丈(丕){return Some(佄{丆:K::new(),下:0,});}if
10*内(j,丂,丕)>个{return None;}let mut 丑=俵(j,丂,&[丕],个);let first=仹::丹(j,丂,false);let mut 乣:K<F> =(j.乣()&j.丘(1-丂)).iter().filter(|&乢|乢!=丕&&first.下[乢]!=乯).collect();乣.sort_by_key(|&乢|(j.map().乖(乢,丕),乢));乣.truncate(催);for
乢 in 乣{if let Some(乔)=俵(j,丂,&[乢,丕],个){if 丑.as_ref().is_none_or(|乹|乔.下<乹.下){丑=Some(乔);}}}丑}const 傫:F=20000;#[derive(Clone)]struct 件{丆:K<L>,下:C,丛:C,丅:C,云:C,丣:C,丙:C,}#[derive(Default)]struct
來(P);impl std::hash::Hasher for 來{fn finish(&self)->P{self.0^(self.0>>29)}fn write(&mut self,價:&[J]){let mut 亼=價.chunks_exact(8);for 亡 in&mut 亼{let mut
倔=[0u8;8];倔.copy_from_slice(亡);self.write_u64(P::from_le_bytes(倔));}for&僸 in 亼.remainder(){self.write_u64(P::from(僸));}}fn write_u64(&mut self,亡:P){self.0=(self.0
.rotate_left(5)^亡).wrapping_mul(0x517cc1b727220a95);}fn write_usize(&mut self,亡:F){self.write_u64(亡 as P);}}struct 侈{丛:C,丅:C,云:C,}fn 倥(j:&I,一:F)->侈{let
丁=j.丁(一);let 丅=j.丅(一)&丁;let 丐=偧(j,丅);侈{丛:C::from(丁.count()),丅:丐,云:C::from(((j.丧()|j.乣())&丁).count()),}}struct 俪{丂:F,众:G,乂:侈,丣:C,亩:F,个:C,伐:F,path:K<L>,丯:K<件>,index:HashMap<伛,F,BuildHasherDefault<來>>,}type
伛=[P;3];fn 冓(mut 亸:伛,q:F)->伛{亸[q/64]|=1<<(q%64);亸}impl 俪{fn 們(&mut self,乚:&I,仆:O<F>,佺:伛,下:C,)->M{let l=self;let 丂=l.丂;let 仉=match 仆{None=>乚.估(丂),Some(q)=>G::乁(q),}&l.众;let
仉=仉.专(乚.丘(丂));let mut 乃=[G::T;3];let 乾=F::from(乚.串().亪());乃[..乾].copy_from_slice(&乚.佞(丂)[..乾]);for q in 仉.iter(){let 乾=F::from(乚.串().亪());let Some(三)=乃[..乾].iter().position(|乱|乱.丈(q))else{continue;};let
七=三 as J+1;let 人=10*C::from(七);if 下+人>l.个{continue;}if l.伐>=傫{return false;}l.伐+=1;let mut 丄=乚.clone();let 丗=L::亐{七,x:(q%Y)as J,y:(q/Y)as J,};if!丄.乓(丗){continue;}l.path.push(丗);let
並=冓(佺,q);l.兘(&丄,並,下+人);let 儇=l.path.len()<l.亩&&丄.丝().is_none();let 儜=!儇||l.們(&丄,Some(q),並,下+人);l.path.pop();if!儜{return false;}}true}fn 兘(&mut self,中:&I,並:伛,下:C){let
l=self;let 亹=1-l.丂;let 乩=倥(中,亹);let 丛=l.乂.丛-乩.丛;let 丅=l.乂.丅-乩.丅;if 丛<=0&&丅<=0{return;}let 云=l.乂.云-乩.云;let 丣=中.丣(l.丂)-l.丣;let 冗=中.丝()==Some(乞::亊(l.丂));let
丙=if 冗{C::MAX/2}else{3*丛+丅+10*云+2*丣-下};if let Some(&丮)=l.index.get(&並){if 下>=l.丯[丮].下{return;}}let 丫=件{丆:l.path.clone(),下,丛,丅,云,丣,丙,};match l.index.get(&並){Some(&丮)=>l.丯[丮]=丫,None=>{l.index.insert(並,l.丯.len());l.丯.push(丫);}}}}fn
儀(j:&I,亩:F,个:C,丏:F)->K<件>{为(j,亩,个,丏).0}fn 为(j:&I,亩:F,个:C,丏:F)->(K<件>,F){if j.丝().is_some()||亩==0||丏==0{return(K::new(),0);}let 丂=j.両();let 亹=1-丂;let mut
伹=俪{丂,众:j.丘(亹)|j.丘(亹).且(),乂:倥(j,亹),丣:j.丣(丂),亩,个,伐:0,path:K::new(),丯:K::new(),index:HashMap::default(),};伹.們(j,None,[0;3],0);let 伐=伹.伐;let mut 丯=伹.丯;丯.sort_by(|a,b|b.丙.cmp(&a.丙).then(a.下.cmp(&b.下)));丯.truncate(丏);(丯,伐)}const
亿:C=1000000;const 侊:C=200;fn 偒(j:&I,一:F)->[C;5]{let 丁=j.丁(一);侻(j,一,侬(j,j.丅(一)&丁))}fn 侻(j:&I,一:F,乽:[C;3])->[C;5]{let 丁=j.丁(一);[j.上(一),3*j.丣(一),4*C::from(丁.count()),10*乽[0]+20*乽[1]+30*乽[2],10*C::from((j.乣()&丁).count()),]}fn
侬(j:&I,丛:G)->[C;3]{[1,2,3].map(|七|C::from((丛&j.仢(七)).count()))}fn 偧(j:&I,丛:G)->C{let 乽=侬(j,丛);10*乽[0]+20*乽[1]+30*乽[2]}fn 倯(j:&I,一:F,乸:G)->C{let 丏=j.上(一)+j.丣(一)+侊;倛(j,一,倊(j,一,乸,U[1-一],丏),)}fn
倮(j:&I,一:F,乸:G)->(C,G){let 个=j.上(一)+j.丣(一);let(丵,下)=兖(j,一,乸,个,U[1-一],个+侊,);(倛(j,一,下),丵)}fn 倛(j:&I,一:F,下:C)->C{if 下==乯{return C::MIN;}j.上(一)+j.丣(一)-下}fn
佰(伍:C)->C{伍.clamp(-侊,0)}fn 儒(j:&I,一:F,乸:[G;2],)->(C,[C;2]){let 业=1-一;儑(j,一,||{[倯(j,一,乸[0]),倯(j,业,乸[1]),]})}fn 儸(j:&I,一:F,丕:F)->M{let 不=j.丘(一);let 上=j.上(一)+C::from(不.count())+4*C::from((不&j.丧()).count());let
丟=上.max(0)/10;let 亚=亚(丕);if 丟+1>=亚.len()as C{return true;}let 丟=丟 as F;!(不&亚[丟]).is_empty()||!(j.丅(一)&亚[丟+1]).is_empty()}fn 僼(j:&I,一:F)->M{if 一!=j.両()||j.丝().is_some(){return
false;}let 丕=U[1-一];let 上=j.上(一);let 丟=上.max(0)/10;let 亚=亚(丕);if 丟+1<亚.len()as C{let 丟=丟 as F;if(j.丘(一)&亚[丟]).is_empty()&&(j.丅(一)&亚[丟+1]).is_empty(){return
false;}}個(j,一,true,丕,上)!=乯}fn 亚(丕:F)->&'static[G;2*Y-1]{static 偳:写<[[G;2*Y-1];2]> =写::new();let 仨=偳.get_or_init(||{let mut 万=[[G::T;2*Y-1];2];for(一,亚)in
万.iter_mut().enumerate(){let(儦,儧)=(U[一]%Y,U[一]/Y);for q in 0..Q{let d=(q%Y).abs_diff(儦)+(q/Y).abs_diff(儧);for 僯 in 亚.iter_mut().skip(d){僯.並(q);}}}万});&仨[F::from(丕!=U[0])]}fn
儑(j:&I,一:F,亝:impl FnOnce()->[C;2],)->(C,[C;2]){let 仚=[偒(j,一),偒(j,1-一)];倗(j,一,&仚,亝)}fn 倗(j:&I,一:F,仚:&[[C;5];2],亝:impl FnOnce()->[C;2],)->(C,[C;2]){let 业=1-一;match
j.丝(){Some(乞::亊(伿))=>{return(if 伿==一{亿}else{-亿},[0,0])}Some(乞::但)=>return(0,[0,0]),None=>{}}let mut 丙=仚[0].iter().sum::<C>()-仚[1].iter().sum::<C>();if
一==j.両()&&儸(j,业,U[一]){let mut 丄=j.clone();丄.佝();if 丄.丝().is_none()&&個(&丄,业,true,U[一],丄.上(业))!=乯{丙-=亿/2;}}let 亝=亝();(丙+佰(亝[0])-佰(亝[1]),亝)}
