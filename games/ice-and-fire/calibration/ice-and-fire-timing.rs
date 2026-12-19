// Bundled by cg-bundler from the `ice-and-fire-bot-timing` package. Minified (ADR 0045).
type C=usize;type I=u8;type 世=u32;type U=u64;type 乷=i32;type G=i64;type 久=f64;type 丧=bool;type P=String;type 乄=Instant;type O<T>=Vec<T>;type M<T>=Option<T>;use
std::cmp::Ordering as 伆;use std::process::exit as 佦;use std::cell::RefCell;use std::collections::HashMap;use std::collections::hash_map::DefaultHasher;use
std::fmt::Write;use std::hash::BuildHasherDefault;use std::hint::{black_box,spin_loop};use std::io::{self,BufRead,Write as 伞};use std::ops::{BitAnd,BitOr,BitOrAssign,Not};use
std::str::Lines;use std::sync::Arc;use std::time::{Duration,Instant};const 伊:世=1;const 伔:世=2;const 伖:U=42;const 伕:U=120;const 伛:U=500;const 伜:&str="\
8\n\
1 0\n\
2 2\n\
3 4\n\
5 5\n\
6 6\n\
8 7\n\
9 9\n\
10 11\n\
";const 伝:&str="\
25\n\
20\n\
8\n\
19\n\
OOO##....###\n\
.OO#.....###\n\
.OO#.....###\n\
.OOOO....###\n\
.OOO.....###\n\
#OOOXXXXX.##\n\
##OOO.XXXX.#\n\
###...XXXXX.\n\
###.....XXX.\n\
###.....#XX.\n\
###.....#XXX\n\
###....##XXX\n\
3\n\
0 0 0 0\n\
0 1 1 0\n\
1 0 11 11\n\
10\n\
0 1 1 4 3\n\
0 2 1 2 6\n\
0 5 1 3 6\n\
0 8 1 4 6\n\
1 3 1 8 8\n\
1 4 1 6 7\n\
1 6 1 6 6\n\
1 7 1 6 5\n\
1 9 1 5 5\n\
1 10 1 4 5\n\
";fn 丄(丞:世)->M<Duration>{let 乜=U::from(丞.checked_sub(伔)?);Some(Duration::from_millis((伖+乜).min(伕),))}fn 仾(l:&L)->C{let 丅=l.丕();let 丈=l.丈(丅);let mut 专=O::new();仞(l,&mut
专);let 乁=伥(l,Q[1-丅],丈).map_or(0,|c|c.专.len());let 亐=伨(l,5,丈,4).len();专.len()+乁+亐}fn 伄()->Result<L,P>{L::read(伜,伝,丯::乸,8)}fn 仆(l:&L,企:乄)->(U,Duration){let
乛=乄::now();let mut 丛=0u64;let mut 什=Duration::ZERO;loop{let 丒=乄::now();if 丒+什*2>=企{break;}black_box(仾(black_box(l)));什=什.max(丒.elapsed());丛+=1;}let 乒=乛.elapsed();while
乄::now()<企{spin_loop();}(丛,乒)}const 仐:&str="CG_WORKLOAD_MS";const 伈:C=10;fn 伤(丳:U,佖:C)->Result<O<久>,P>{let 乞=伄()?;Ok((0..佖).filter_map(|_|{let(丛,乒)=仆(&乞,乄::now()+Duration::from_millis(丳));亹(丛,乒)}).collect())}fn
伺(並:&str)->乷{let Some(丳)=並.trim().parse::<U>().ok().filter(|&丳|丳>0)else{eprintln!("timing: {} must be a positive number of milliseconds, not {:?}",仐,並);return
2;};match 伤(丳,伈){Ok(佒)=>{for 乤 in 佒{println!("{:.2}",乤);}0}Err(乎)=>{eprintln!("timing: cannot read the workload's position: {}",乎);1}}}fn 亹(丛:U,乒:Duration)->M<久>{let
丳=乒.as_secs_f64()*1e3;(丳>0.0).then(||丛 as 久/丳)}fn 伾(l:&L,专:&[K])->O<K>{let 丅=l.丕();let mut 且=l.clone();let mut 代=O::new();for&丂 in 专{let mut q=且.clone();if
q.丨(丂)&&q.三()!=Some(丹::乔(丅)){且=q;代.push(丂);}}代}fn 伹(l:&L)->P{let 乏=l.map();let mut 並:P=(0..J*J).map(|h|if 乏.丸.w(h){'.'}else{'#'}).collect();for h in 乏.丙.iter(){let
_=write!(並," {},{}",h%J,h/J);}並}struct 仏{丞:世,丄:M<U>,read:久,亓:M<久>,亚:久,乀:M<久>,乤:M<久>,}#[derive(Default)]struct 仈{k:&'static str,map:P,乶:O<仏>,}fn 丳(丘:M<久>,digits:C)->P{丘.map_or("-".to_string(),|v|format!("{v:.digits$}"))}impl
仈{fn 下(&self)->P{let mut 下=format!("timing v{} {} | map {} | turn:target/read/gap/policy/answer/speed |",伊,self.k,self.map);for t in&self.乶{let 丄=t.丄.map_or("-".to_string(),|v|v.to_string());let
_=write!(下," {}:{}/{}/{}/{}/{}/{}",t.丞,丄,丳(Some(t.read),2),丳(t.亓,1),丳(Some(t.亚),1),丳(t.乀,2),丳(t.乤,1),);}下}}fn 乀(l:&L)->P{let mut 专=O::new();仞(l,&mut 专);伡(&伾(l,&专))}fn
main(){if let Ok(並)=std::env::var(仐){佦(伺(&並));}let 佔=io::stdin();let 何=io::stdout();let mut 习=仈::default();let mut 亿:M<乄> =None;let 乞=伄();let 佃=乶(佔.lock(),何.lock(),|乫,並,丞,乛|{let
佉=乛.elapsed();let 亓=亿.map(|为|乛.saturating_duration_since(为));let l=match L::read(乫,並,丯::乸,丞){Ok(l)=>l,Err(乎)=>{eprintln!("timing: cannot read the input: {}",乎);亿=Some(乄::now());return
"WAIT".to_string();}};if 习.map.is_empty(){习.k=if l.丕()==0{"red"}else{"blue"};习.map=伹(&l);}let mut 乤=None;if 丞==1{if let Ok(乞)=&乞{let(丛,乒)=仆(乞,乄::now()+Duration::from_millis(伛));乤=亹(丛,乒);}}let
佗=乄::now();let 乀=乀(&l);let 亚=佗.elapsed();let 仠=丄(丞);习.乶.push(仏{丞,丄:仠.map(|d|d.as_millis()as U),read:佉.as_secs_f64()*1e3,亓:亓.map(|d|d.as_secs_f64()*1e3),亚:亚.as_secs_f64()*1e3,乀:None,乤,});eprintln!("{}",习.下());if
let(Some(佣),Ok(乞))=(仠,&乞){let(丛,乒)=仆(乞,乛+佣);if let Some(之)=习.乶.last_mut(){之.乤=亹(丛,乒);}}if let Some(之)=习.乶.last_mut(){之.乀=Some(乛.elapsed().as_secs_f64()*1e3);}亿=Some(乄::now());乀});if
let Err(乎)=佃{eprintln!("timing: {}",乎);佦(1);}}struct 乓{l:[U;4],}impl 乓{fn 乣(位:U)->Self{let mut 亘=位;乓{l:[亠(&mut 亘),亠(&mut 亘),亠(&mut 亘),亠(&mut 亘),],}}#[inline]fn
亶(&mut self)->U{let[亝,亽,亾,亅]=&mut self.l;let result=亝.wrapping_add(*亅).rotate_left(23).wrapping_add(*亝);let t=*亽<<17;*亾^=*亝;*亅^=*亽;*亽^=*亾;*亝^=*亅;*亾^=t;*亅=亅.rotate_left(45);result}#[inline]fn
丬(&mut self,n:U)->U{assert!(n>0);let mut 些=u128::from(self.亶())*u128::from(n);if(些 as U)<n{let 佘=n.wrapping_neg()%n;while(些 as U)<佘{些=u128::from(self.亶())*u128::from(n);}}(些>>64)as
U}fn 仾(&mut self)->久{(self.亶()>>11)as 久*(1.0/(1u64<<53)as 久)}fn 亙<'a,T>(&mut self,乬:&'a[T])->M<&'a T>{if 乬.is_empty(){None}else{乬.get(self.丬(乬.len()as
U)as C)}}fn 件<T>(&mut self,乬:&mut[T]){for i in(1..乬.len()).rev(){let j=self.丬(i as U+1)as C;乬.swap(i,j);}}}fn 亠(l:&mut u64)->U{*l=l.wrapping_add(0x9E3779B97F4A7C15);let
mut z=*l;z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9);z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB);z^(z>>31)}const J:C=12;const Y:C=J*J;const 临:C=4*J;const
乆:U=(1<<临)-1;const 予:U=1|1<<12|1<<24|1<<36;const 亦:U=予<<11;const 仌:U=(1<<J)-1;#[derive(Clone,Copy,Debug,PartialEq)]struct F([U;3]);impl F{const Z:F=F([0;3]);const
伇:F=F([乆;3]);#[inline]fn h(h:C)->F{let mut 主=F::Z;主.不(h);主}#[inline]fn w(self,h:C)->丧{(self.0[h/临]>>(h%临))&1!=0}#[inline]fn 不(&mut self,h:C){self.0[h/临]|=1<<(h%临);}#[inline]fn
clear(&mut self,h:C){self.0[h/临]&=!(1<<(h%临));}#[inline]fn is_empty(self)->丧{self.0[0]|self.0[1]|self.0[2]==0}#[inline]fn 仅(self)->[U;3]{self.0}#[inline]fn
count(self)->世{self.0[0].count_ones()+self.0[1].count_ones()+self.0[2].count_ones()}#[inline]fn 丰(self,丆:F)->F{F([self.0[0]&!丆.0[0],self.0[1]&!丆.0[1],self.0[2]&!丆.0[2],])}#[inline]fn
iter(self)->亥{亥{亲:self.0,为:0,}}fn nth(self,mut n:C)->M<C>{for(丶,&乡)in self.0 .iter().enumerate(){let 七=乡.count_ones()as C;if n<七{let mut 亼=乡;for _ in 0..n{亼&=亼-1;}return
Some(丶*临+亼.trailing_zeros()as C);}n-=七;}None}#[inline]fn 佑(self)->F{let[a,b,c]=self.0;F([(a>>J)|((b&仌)<<(临-J)),(b>>J)|((c&仌)<<(临-J)),c>>J,])}#[inline]fn
低(self)->F{let[a,b,c]=self.0;F([(a<<J)&乆,((b<<J)&乆)|(a>>(临-J)),((c<<J)&乆)|(b>>(临-J)),])}#[inline]fn 住(self)->F{let[a,b,c]=self.0;F([(a>>1)&!亦&乆,(b>>1)&!亦&乆,(c>>1)&!亦&乆,])}#[inline]fn
佐(self)->F{let[a,b,c]=self.0;F([(a<<1)&!予&乆,(b<<1)&!予&乆,(c<<1)&!予&乆,])}#[inline]fn 丗(self)->F{let g=self;g.佑()|g.低()|g.住()|g.佐()}}impl BitAnd for F{type
Output=F;#[inline]fn bitand(self,丆:F)->F{F([self.0[0]&丆.0[0],self.0[1]&丆.0[1],self.0[2]&丆.0[2],])}}impl BitOr for F{type Output=F;#[inline]fn bitor(self,丆:F)->F{F([self.0[0]|丆.0[0],self.0[1]|丆.0[1],self.0[2]|丆.0[2],])}}impl
BitOrAssign for F{#[inline]fn bitor_assign(&mut self,丆:F){*self=*self|丆;}}impl Not for F{type Output=F;#[inline]fn not(self)->F{F::伇.丰(self)}}struct 亥{亲:[U;3],为:C,}impl
Iterator for 亥{type Item=C;#[inline]fn next(&mut self)->M<C>{let g=self;while g.为<3{let 乡=g.亲[g.为];if 乡!=0{g.亲[g.为]=乡&(乡-1);return Some(g.为*临+乡.trailing_zeros()as
C);}g.为+=1;}None}}#[derive(Clone,Copy)]enum K{书{万:世,x:I,y:I},也{o:I,x:I,y:I},乹{x:I,y:I},乺{x:I,y:I},亪,}impl K{fn 余(&self)->P{match*self{K::书{万,x,y}=>format!("MOVE {} {x} {y}",万),K::也{o,x,y}=>format!("TRAIN {} {x} {y}",o),K::乹{x,y}=>format!("BUILD MINE {x} {y}"),K::乺{x,y}=>format!("BUILD TOWER {x} {y}"
),K::亪=>"WAIT".to_string(),}}}fn 伡(专:&[K])->P{if 专.is_empty(){return "WAIT".to_string();}let mut 下=P::with_capacity(16*专.len());for(丶,丂)in 专.iter().enumerate(){if
丶>0{下.push(';');}下.push_str(&丂.余());}下}#[derive(Clone,Copy,PartialEq,Default)]enum 丯{仒,佧,仑,#[default]乸,}impl 丯{fn 乐(self)->I{match self{丯::仒=>1,_=>3,}}fn
二(self)->丧{matches!(self,丯::仑|丯::乸)}fn 亍(self)->丧{self==丯::乸}fn 伲(self)->丧{matches!(self,丯::仑|丯::乸)}}const 丿:I=I::MAX;struct 乇{业:F,丸:F,丙:F,丼:Box<[I]>,丗:[[[I;4];Y];2],}thread_local!{static
伍:RefCell<M<Arc<乇>>> =const{RefCell::new(None)};}impl 乇{fn 仵(业:F,丙:F)->Arc<乇>{伍.with(|之|{let mut 之=之.borrow_mut();if let Some(乏)=之.as_ref(){if 乏.业==业&&乏.丙==丙{return
Arc::clone(乏);}}let 乏=Arc::new(乇::于(业,丙));*之=Some(Arc::clone(&乏));乏})}fn 于(业:F,丙:F)->乇{let 丸=!业;const 优:[[(乷,乷);4];2]=[[(0,-1),(1,0),(0,1),(-1,0)],[(0,1),(-1,0),(0,-1),(1,0)],];let
mut 丗=[[[丿;4];Y];2];for(k,乜)in 优.iter().enumerate(){for h in 丸.iter(){let(x,y)=((h%J)as 乷,(h/J)as 乷);let mut 七=0;for&(伬,伭)in 乜{let(仧,仨)=(x+伬,y+伭);if(0..J
as 乷).contains(&仧)&&(0..J as 乷).contains(&仨){let q=仨 as C*J+仧 as C;if 丸.w(q){丗[k][h][七]=q as I;七+=1;}}}}}let mut 丼=vec![丿;Y*Y].into_boxed_slice();let mut
人=[0u8;Y];for 丠 in 丸.iter(){let 乚=&mut 丼[丠*Y..(丠+1)*Y];乚[丠]=0;人[0]=丠 as I;let(mut 亯,mut 仂)=(0,1);while 亯<仂{let h=人[亯]as C;亯+=1;for&q in&丗[0][h]{if q!=丿&&乚[q
as C]==丿{乚[q as C]=乚[h]+1;人[仂]=q;仂+=1;}}}}乇{业,丸,丙,丼,丗,}}#[inline]fn 丼(&self,丠:C,仃:C)->I{self.丼[丠*Y+仃]}}impl L{fn 佈(&self,丑:&mut 乓,东:&mut Vec<K>){东.clear();if
self.三.is_some(){return;}let mut 且=self.clone();let mut 仭=[0u8,1,2];if 丑.丬(4)==0{丑.件(&mut 仭);}for 伿 in 仭{match 伿{0=>且.但(丑,东),1=>且.佇(丑,东),_=>且.佅(丑,东),}if
且.三.is_some(){break;}}}fn 亢(&mut self,丂:K,东:&mut Vec<K>)->丧{let 丛=self.丨(丂);if 丛{东.push(丂);}丛}fn 但(&mut self,丑:&mut 乓,东:&mut Vec<K>){let g=self;let k=g.丕;let
mut 上=[0u8;Y];let mut 七=0;for h in(g.p[k]&g.丽).iter(){上[七]=h as I;七+=1;}丑.件(&mut 上[..七]);for&h in&上[..七]{let h=C::from(h);if 丑.丬(5)==0{continue;}let 万=g.丷[h];let
丄=if 丑.丬(4)==0{Q[1-k]}else{let 伧=丑.丬(U::from(g.map.丸.count()))as C;g.map.丸.nth(伧).unwrap_or(h)};let 丂=K::书{万,x:(丄%J)as I,y:(丄/J)as I,};if!g.亢(丂,东){let
举=g.丵(k,g.亂(h))&F::h(h).丗();if let Some(仺)=亙(举,丑){let 丂=K::书{万,x:(仺%J)as I,y:(仺/J)as I,};g.亢(丂,东);}}if g.三.is_some(){return;}}}fn 佇(&mut self,丑:&mut 乓,东:&mut
Vec<K>){let g=self;let k=g.丕;for _ in 0..丑.丬(5){let mut o=match 丑.丬(10){0..=5=>1,6..=8=>2,_=>3,}.min(g.与.乐());while o>0&&g.丈[k]<10*G::from(o){o-=1;}if
o==0{return;}let 举=g.乲(k)&g.丵(k,o);let 仫=举.丰(g.一[k]);let 佄=if!仫.is_empty()&&丑.丬(4)!=0{仫}else{举};let Some(h)=亙(佄,丑)else{continue;};let 丂=K::也{o,x:(h%J)as
I,y:(h/J)as I,};g.亢(丂,东);if g.三.is_some(){return;}}}fn 佅(&mut self,丑:&mut 乓,东:&mut Vec<K>){let k=self.丕;for _ in 0..丑.丬(3){if self.丈[k]<15{return;}let
互=self.一[k]&self.乲(k)&self.云();let 両=self.与.二()&&(!self.与.亍()||丑.丬(3)!=0);let(举,丂):(F,fn(I,I)->K)=if 両{(互&self.map.丙,|x,y|K::乹{x,y})}else if self.与.亍(){(互.丰(self.map.丙),|x,y|K::乺{x,y,})}else{return;};if
let Some(h)=亙(举,丑){self.亢(丂((h%J)as I,(h/J)as I),东);}}}fn 佪(&mut self,丑:&mut 乓)->丹{let mut 丞=O::new();loop{if let Some(三)=self.三{return 三;}self.佈(丑,&mut
丞);self.佂(&丞);}}}fn 亙(上:F,丑:&mut 乓)->M<C>{let 七=上.count();if 七==0{return None;}上.nth(丑.丬(U::from(七))as C)}const 伓:世=100;const 众:G=20;const 亇:G=15;const
会:[G;3]=[1,4,20];const Q:[C;2]=[0,Y-1];#[derive(Clone,Copy,PartialEq)]enum 丹{乔(C),伉,}#[derive(PartialEq)]enum 丮{亩,亨,事,}#[derive(Clone)]struct L{map:Arc<乇>,与:丯,一:[F;2],r:[F;2],両:F,丢:F,p:[F;2],o:[F;3],丽:F,丷:[世;Y],丈:[G;2],丌:[G;2],丕:C,乊:世,乌:世,三:M<丹>,乖:丧,}impl
L{fn 佫(&self,丆:&L)->丧{let g=self;Arc::ptr_eq(&g.map,&丆.map)&&g.与==丆.与&&g.一==丆.一&&g.r==丆.r&&g.両==丆.両&&g.丢==丆.丢&&g.p==丆.p&&g.o==丆.o&&g.丽==丆.丽&&g.丷==丆.丷&&g.丈==丆.丈&&g.丌==丆.丌&&g.丕==丆.丕&&g.乊==丆.乊&&g.乌==丆.乌&&g.三==丆.三}}fn
仟(mut 乃:F,一:F)->F{loop{let q=(乃|乃.丗())&一;if q==乃{return 乃;}乃=q;}}fn 丱(一:F,井:C)->F{if!一.w(井){return F::Z;}let mut 乃=F::h(井);loop{let q=(乃|乃.丗())&一;if q==乃{return
乃;}乃=q;}}impl L{fn 乣(业:&[丧;Y],仦:&[(C,C)],与:丯,)->L{debug_assert!(与.伲()||仦.is_empty());let mut 亣=F::Z;for(h,_)in 业.iter().enumerate().filter(|&(_,&伶)|伶){亣.不(h);}let
mut 丙=F::Z;for&(x,y)in 仦{if x<J&&y<J&&!亣.w(y*J+x){丙.不(y*J+x);}}let mut 一=[F::h(Q[0]),F::h(Q[1])];let 仔=Y-1-J;if!亣.w(仔){一[1].不(仔);}let mut l=L{map:乇::仵(亣,丙),与,一,r:[F::Z;2],両:F::Z,丢:F::Z,p:[F::Z;2],o:[F::Z;3],丽:F::Z,丷:[0;Y],丈:[众;2],丌:[0;2],丕:0,乊:1,乌:1,三:None,乖:true,};l.r=[丱(l.一[0],Q[0]),丱(l.一[1],Q[1])
];l.仹(0);l}fn 丕(&self)->C{self.丕}fn 乊(&self)->世{self.乊}fn 三(&self)->M<丹>{self.三}fn 与(&self)->丯{self.与}fn 乱(&self,k:C)->G{let g=self;let p=g.p[k];g.丈[k]+10*G::from((p&g.o[0]).count())+20*G::from((p&g.o[1]).count())+30*G::from((p&g.o[2]).count())}fn
丈(&self,k:C)->G{self.丈[k]}fn 丌(&self,k:C)->G{self.丌[k]}fn 佩(&self)->世{self.乌}fn 伀(&self,k:C)->C{self.p[k].count()as C}fn map(&self)->&乇{&self.map}fn 严(&self,k:C)->F{self.一[k]}fn
r(&self,k:C)->F{self.r[k]}fn p(&self,k:C)->F{self.p[k]}fn 仿(&self,h:C)->M<(世,I)>{let g=self;(g.p[0]|g.p[1]).w(h).then(||(g.丷[h],g.亂(h)))}fn 亳(&self)->F{self.p[self.丕]&self.丽}fn
乢(&self)->F{self.両}fn 乍(&self)->F{self.丢}fn 你(&self,h:C)->M<I>{(h<Y&&(self.p[0]|self.p[1]).w(h)).then(||self.亂(h))}fn 佡(&self,o:I)->F{debug_assert!((1..=3).contains(&o));self.o[C::from(o)-1]}fn
丷(&self,h:C)->M<世>{(h<Y&&(self.p[0]|self.p[1]).w(h)).then(||self.丷[h])}fn 仹(&mut self,k:C){let g=self;if g.乖{debug_assert_eq!(g.r,[丱(g.一[0],Q[0]),丱(g.一[1],Q[1])]);}else{g.r=[丱(g.一[0],Q[0]),丱(g.一[1],Q[1])];g.乖=true;}let
伩=g.p[k].丰(g.r[k]);g.亻(伩);g.付();g.丈[k]+=g.丌[k];if g.丈[k]<0{g.丈[k]=0;g.亻(g.p[k]);}g.丽|=g.p[k];}fn 付(&mut self){for k in 0..2{self.仗(k);}}fn 仗(&mut self,k:C){let
g=self;let r=g.r[k];let p=r&g.p[k];let mut 丌=G::from(r.count())+4*G::from((r&g.両).count());for(o,佢)in 会.iter().enumerate(){丌-=佢*G::from((p&g.o[o]).count());}g.丌[k]=丌;}fn
伯(&mut self){let g=self;if g.三.is_some(){return;}if g.丕==1{if g.乊>=伓{g.三=Some(match g.乱(0).cmp(&g.乱(1)){伆::Greater=>丹::乔(0),伆::Less=>丹::乔(1),伆::Equal=>丹::伉,});return;}g.乊+=1;}g.丕=1-g.丕;g.仹(g.丕);}fn
佂(&mut self,专:&[K]){let g=self;if g.三.is_some(){return;}let 亮=g.乌;for&丂 in 专{if g.伫(丂,亮){continue;}g.丨(丂);if g.三.is_some(){return;}}g.伯();}fn 伫(&self,丂:K,亮:世)->丧{let
g=self;match 丂{K::亪=>true,K::书{万,x,y}=>{g.乧(x,y).is_none()||万>=亮||g.仝(g.丕,万).is_none()}K::也{o,x,y}=>{g.乧(x,y).is_none()||o==0||o>g.与.乐()}K::乹{x,y}|K::乺{x,y}=>{g.乧(x,y).is_none()}}}#[inline]fn
乧(&self,x:I,y:I)->M<C>{let(x,y)=(C::from(x),C::from(y));(x<J&&y<J&&!self.map.业.w(y*J+x)).then_some(y*J+x)}fn 仝(&self,k:C,万:世)->M<C>{self.p[k].iter().find(|&h|self.丷[h]==万)}#[inline]fn
亂(&self,h:C)->I{if self.o[0].w(h){1}else if self.o[1].w(h){2}else{3}}fn 伢(&self,乘:C)->F{let 乍=self.丢&self.一[乘];let r=self.r[乘];乍|(r&(r&乍).丗())}fn 丵(&self,k:C,o:I)->F{let
g=self;debug_assert!((1..=3).contains(&o));let 乘=1-k;let p=g.p[0]|g.p[1];let 伮=g.云();let 佞=match o{1 if g.与==丯::仒=>g.o[1]|g.o[2],1=>p,2=>g.o[1]|g.o[2],_=>F::Z,};let
丵=伮|g.一[乘].丰(佞);if o<3{丵.丰(g.伢(乘))}else{丵}}fn 乲(&self,k:C)->F{self.r[k]|self.r[k].丗()}fn 云(&self)->F{let g=self;let p=g.p[0]|g.p[1];let 伴=F::h(Q[0])|F::h(Q[1]);g.map.丸.丰(p|g.両|g.丢|伴)}fn
丨(&mut self,丂:K)->丧{let g=self;if g.三.is_some(){return false;}let k=g.丕;let 乕=match 丂{K::亪=>return false,K::也{o,x,y}=>g.佛(k,o,x,y),K::书{万,x,y}=>g.伻(k,万,x,y),K::乹{x,y}=>g.于(k,true,x,y),K::乺{x,y}=>g.于(k,false,x,y),};let
Some(乕)=乕 else{return false;};match 乕{丮::亩=>{}丮::亨 if g.乖=>{g.r[k]=仟(g.r[k],g.一[k]);}丮::事 if g.乖=>{g.r[k]=仟(g.r[k],g.一[k]);g.r[1-k]=丱(g.一[1-k],Q[1-k]);}丮::亨=>g.r[k]=丱(g.一[k],Q[k]),丮::事=>{g.r=[丱(g.一[0],Q[0]),丱(g.一[1],Q[1])];}}debug_assert!(!g.乖||g.r==[丱(g.一[0],Q[0]),丱(g.一[1],Q[1])]);if
乕==丮::事{g.付();}else{g.仗(k);}if!g.一[0].w(Q[0]){g.三=Some(丹::乔(1));}else if!g.一[1].w(Q[1]){g.三=Some(丹::乔(0));}true}fn 亻(&mut self,上:F){let g=self;g.p[0]=g.p[0].丰(上);g.p[1]=g.p[1].丰(上);for
o in&mut g.o{*o=o.丰(上);}g.丽=g.丽.丰(上);}fn 任(&mut self,k:C,h:C)->丮{let g=self;g.亻(F::h(h));g.両.clear(h);g.丢.clear(h);let 乘=1-k;if g.一[乘].w(h){g.一[乘].clear(h);g.一[k].不(h);丮::事}else
if g.一[k].w(h){丮::亩}else{g.一[k].不(h);丮::亨}}fn 佛(&mut self,k:C,o:I,x:I,y:I)->M<丮>{let g=self;if o==0||o>g.与.乐(){return None;}let h=g.乧(x,y)?;let 丁=10*G::from(o);if
g.丈[k]<丁||!g.乲(k).w(h)||!g.丵(k,o).w(h){return None;}let 乕=g.任(k,h);g.仮(k,o,h,g.乌);g.乌=g.乌.saturating_add(1);g.丈[k]-=丁;Some(乕)}fn 仮(&mut self,k:C,o:I,h:C,万:世){self.p[k].不(h);self.o[C::from(o)-1].不(h);self.丷[h]=万;}fn
伻(&mut self,k:C,万:世,x:I,y:I)->M<丮>{let g=self;let 丄=g.乧(x,y)?;let 丠=g.仝(k,万)?;if!g.丽.w(丠){return None;}let o=g.亂(丠);let 丫=g.丵(k,o);let 个=g.map.丗[k][丠];if
个.contains(&(丄 as I))&&!丫.w(丄){return None;}let mut 丟=g.map.丼(丠,丄);let mut 乿=None;for&q in 个.iter().take_while(|&&q|q!=丿){let q=C::from(q);let 丼=g.map.丼(q,丄);if
丼<丟&&丫.w(q){丟=丼;乿=Some(q);}}let 乿=乿?;let 乕=g.任(k,乿);g.p[k].clear(丠);g.o[C::from(o)-1].clear(丠);g.丽.clear(丠);g.仮(k,o,乿,万);Some(乕)}fn 于(&mut self,k:C,両:丧,x:I,y:I)->M<丮>{let
g=self;let 传=if 両{g.与.二()}else{g.与.亍()};let h=g.乧(x,y)?;let 伽=g.map.丙.w(h);if!传||g.丈[k]<亇||伽!=両||!g.一[k].w(h)||!g.乲(k).w(h)||!g.云().w(h){return None;}if
両{g.両.不(h);}else{g.丢.不(h);}g.丈[k]-=亇;Some(丮::亩)}}const 伏:G=1000000000;const 乻:G=0;const 今:G=1;const 从:G=2;impl L{fn 佨(&self,_seat:C)->P{let mut 串=P::with_capacity(8+6*self.map.丙.count()as
C);let _=writeln!(串,"{}",self.map.丙.count());for h in self.map.丙.iter(){let _=writeln!(串,"{} {}",h%J,h/J);}串}fn 佬(&self,k:C)->P{let g=self;let 丆=1-k;let
mut 串=P::with_capacity(512);let _=writeln!(串,"{}\n{}\n{}\n{}",g.丈[k],g.丌[k],g.丈[丆],g.丌[丆]);for y in 0..J{for x in 0..J{let h=y*J+x;串.push(if g.map.业.w(h){'#'}else
if g.一[k].w(h){if g.r[k].w(h){'O'}else{'o'}}else if g.一[丆].w(h){if g.r[丆].w(h){'X'}else{'x'}}else{'.'});}串.push('\n');}let mut 两:O<(I,I,C,C)> =O::new();for
丐 in[k,丆]{let 丝=I::from(丐!=k);let mut 亜=|乭:G,h:C|{两.push((丝,乭 as I,h%J,h/J));};if g.一[丐].w(Q[0]){亜(乻,Q[0]);}if g.一[丐].w(Q[1]){亜(乻,Q[1]);}for h in(g.両&g.一[丐]).iter(){亜(今,h);}for
h in(g.丢&g.一[丐]).iter(){亜(从,h);}}两.sort_unstable();let _=writeln!(串,"{}",两.len());for(丐,乭,x,y)in 两{let _=writeln!(串,"{} {} {x} {y}",丐,乭);}let mut p:O<(I,世,I,C,C)>
=O::new();for 丐 in[k,丆]{let 丝=I::from(丐!=k);for h in g.p[丐].iter(){let(万,o)=(g.丷[h],g.亂(h));p.push((丝,万,o,h%J,h/J));}}p.sort_unstable();let _=writeln!(串,"{}",p.len());for(丐,万,o,x,y)in
p{let _=writeln!(串,"{} {} {} {x} {y}",丐,万,o);}串}fn read(乫:&str,丞:&str,与:丯,乊:世,)->Result<L,P>{let mut 丙=O::new();let mut 丏=乫.lines();let 七=亭(&mut 丏,"mine spot count")?;for
_ in 0..七{let[x,y]=乑(乳(&mut 丏,"a mine spot")?,"a mine spot")?;丙.push((亏(x)?,亏(y)?));}仚(丏,"the initial input")?;let mut 丏=丞.lines();let mut 亰=[0i64;4];for(丘,丣)in
亰.iter_mut().zip(["gold","income","opponent's gold","opponent's income",]){let[亸]=乑(乳(&mut 丏,丣)?,丣)?;if 亸.abs()>伏{return Err(format!("{}: {} is out of range",丣,亸));}*丘=亸;}let
mut 业=F::Z;let mut 上=[F::Z;2];let mut r=[F::Z;2];for y in 0..J{let 乚=乳(&mut 丏,"a map row")?.trim();if 乚.len()!=J{return Err(format!("map row {y} is not {} characters: {:?}",J,乚));}for(x,了)in
乚.bytes().enumerate(){let h=y*J+x;match 了{b'#'=>业.不(h),b'.'=>{}b'O'|b'o'|b'X'|b'x'=>{let 丝=C::from(了==b'X'||了==b'x');上[丝].不(h);if 了.is_ascii_uppercase(){r[丝].不(h);}}_=>{return
Err(format!("map row {y} has {:?} at {x}",了 as char))}}}}let 伣=亭(&mut 丏,"building count")?;let mut 两=O::new();for _ in 0..伣{let 乑=乑(乳(&mut 丏,"a building")?,"a building")?;两.push(乑);}let
伀=亭(&mut 丏,"unit count")?;let mut p=O::new();for _ in 0..伀{let 乑=乑(乳(&mut 丏,"a unit")?,"a unit")?;p.push(乑);}仚(丏,"the turn's input")?;let 们=两.iter().find(|仕|仕[0]==0&&仕[1]==乻).ok_or("the bot's own HQ is not among the buildings")?;let
仢=京(们[2],们[3],业)?;let k=Q.iter().position(|&井|井==仢).ok_or_else(||format!("the bot's HQ is at cell {}, not in a corner",仢))?;let mut 价=F::Z;for(x,y)in 丙{if
业.w(y*J+x){return Err(format!("mine spot ({x}, {y}) is a void cell"));}价.不(y*J+x);}let 享=|丝:C|if 丝==0{k}else{1-k};let mut l=L{map:乇::仵(业,价),与,一:[F::Z;2],r:[F::Z;2],両:F::Z,丢:F::Z,p:[F::Z;2],o:[F::Z;3],丽:F::Z,丷:[0;Y],丈:[0;2],丌:[0;2],丕:k,乊,乌:1,三:None,乖:false,};for
丝 in 0..2{let 丐=享(丝);l.一[丐]=上[丝];l.r[丐]=r[丝];l.丈[丐]=亰[2*丝];l.丌[丐]=亰[2*丝+1];}let mut 仩=F::Z;for[丐,乭,x,y]in 两{let 丝=仱(丐)?;let h=京(x,y,业)?;if!上[丝].w(h){return
Err(format!("building at ({x}, {y}) is not on its owner's cell"));}if 仩.w(h){return Err(format!("two buildings at ({x}, {y})"));}仩.不(h);match 乭{乻 if h==Q[享(丝)]=>{}乻=>{return
Err(format!("an HQ at ({x}, {y}), not in its owner's corner"))}今=>l.両.不(h),从=>l.丢.不(h),_=>return Err(format!("unknown building type {}",乭)),}}let mut 亟=F::Z;let
mut 亗=0u32;for[丐,万,o,x,y]in p{let 丝=仱(丐)?;let h=京(x,y,业)?;if!上[丝].w(h){return Err(format!("unit at ({x}, {y}) is not on its owner's cell"));}if 亟.w(h){return
Err(format!("two units at ({x}, {y})"));}if!(1..=3).contains(&o){return Err(format!("unit level {} is not 1, 2 or 3",o));}let 万=世::try_from(万).map_err(|_|format!("unit id {} is out of range",万))?;if
亟.iter().any(|丆|l.丷[丆]==万){return Err(format!("two units have id {}",万));}亟.不(h);l.p[享(丝)].不(h);l.o[o as C-1].不(h);l.丷[h]=万;亗=亗.max(万);}if!亟.is_empty(){l.乌=亗.checked_add(1).ok_or_else(||format!("unit id {} is out of range",亗))?;}l.丽=l.p[k];l.乖=l.r==[丱(l.一[0],Q[0]),丱(l.一[1],Q[1])];Ok(l)}}fn
乳<'a>(丏:&mut Lines<'a>,丣:&str)->Result<&'a str,P>{丏.next().ok_or_else(||format!("the text ends before {}",丣))}fn 仚(mut 丏:Lines<'_>,丣:&str)->Result<(),P>{match
丏.find(|下|!下.trim().is_empty()){Some(下)=>Err(format!("extra text after the end of {}: {:?}",丣,下)),None=>Ok(()),}}fn 乑<const N:C>(下:&str,丣:&str)->Result<[G;N],P>{let
mut 仅=下.split_whitespace();let mut 伂=[0i64;N];for 丘 in&mut 伂{let 伃=仅.next().ok_or_else(||format!("{}: expected {N} numbers in {:?}",丣,下))?;*丘=伃.parse().map_err(|_|format!("{}: {:?} is not an integer",丣,伃))?;}if
仅.next().is_some(){return Err(format!("{}: expected {N} numbers in {:?}",丣,下));}Ok(伂)}fn 亭(丏:&mut Lines<'_>,丣:&str)->Result<C,P>{let[七]=乑(乳(丏,丣)?,丣)?;C::try_from(七).ok().filter(|&七|七<=Y).ok_or_else(||format!("{}: {} is out of range",丣,七))}fn
亏(丘:G)->Result<C,P>{C::try_from(丘).ok().filter(|&丘|丘<J).ok_or_else(||format!("coordinate {} is off the map",丘))}fn 京(x:G,y:G,业:F)->Result<C,P>{let h=亏(y)?*J+亏(x)?;if
业.w(h){return Err(format!("({x}, {y}) is a void cell"));}Ok(h)}fn 仱(丐:G)->Result<C,P>{match 丐{0=>Ok(0),1=>Ok(1),_=>Err(format!("owner {} is not 0 or 1",丐)),}}const
伋:C=4+12;fn 乶(串:impl BufRead,mut 仪:impl 伞,mut 乀:impl FnMut(&str,&str,世,乄)->P,)->Result<(),P>{let mut 丏=仉{仰:串};let Some(乩)=丏.下()?else{return Ok(());};let
mut 乫=format!("{}\n",乩);丏.take(七(&乩,"mine spot count")?,&mut 乫)?;let mut 丞=0;loop{let Some(乩)=丏.下()?else{return Ok(());};let 乛=乄::now();丞+=1;let mut 並=format!("{}\n",乩);丏.take(伋-1,&mut
並)?;for 丣 in["building count","unit count"]{let 下=丏.仲()?;let n=七(&下,丣)?;並.push_str(&下);並.push('\n');丏.take(n,&mut 並)?;}let 乀=乀(&乫,&並,丞,乛);writeln!(仪,"{}",乀).and_then(|()|仪.flush()).map_err(|乎|format!("turn {}: cannot write the answer: {}",丞,乎))?;}}struct
仉<R>{仰:R,}impl<R:BufRead>仉<R>{fn 下(&mut self)->Result<M<P>,P>{let mut 下=P::new();match self.仰.read_line(&mut 下){Ok(0)=>Ok(None),Ok(_)=>Ok(Some(下.trim_end_matches(['\r','\n']).to_string())),Err(乎)=>Err(format!("cannot read input: {}",乎)),}}fn
仲(&mut self)->Result<P,P>{self.下()?.ok_or_else(||"input ended in the middle of a turn".to_string())}fn take(&mut self,n:C,並:&mut String)->Result<(),P>{for
_ in 0..n{並.push_str(&self.仲()?);並.push('\n');}Ok(())}}fn 七(下:&str,丣:&str)->Result<C,P>{match 下.trim().parse::<C>(){Ok(n)if n<=伎=>Ok(n),_=>Err(format!("bad {} {:?}",丣,下)),}}const
伎:C=144;const 伙:G=3;const 伌:G=2;const 伒:C=16;fn 佀(l:&L,东:&mut Vec<K>){let k=l.丕();let mut 佁=介{s:l.clone(),k,亀:1-k,丄:Q[1-k],五:Q[k],丞:l.乊(),东,};佁.亄();}struct
介<'a>{s:L,k:C,亀:C,丄:C,五:C,丞:世,东:&'a mut Vec<K>,}fn 交(h:C)->(I,I){((h%J)as I,(h/J)as I)}fn 亴(万:世,h:C)->K{let(x,y)=交(h);K::书{万,x,y}}fn 份(o:I,h:C)->K{let(x,y)=交(h);K::也{o,x,y}}impl
介<'_>{fn 亄(&mut self){let g=self;if g.以(){return;}g.亵();if g.以(){return;}g.两();g.作();}fn 乨(&self,丠:C,仃:C)->G{G::from(self.s.map().丼(丠,仃))}fn 丨(&mut self,丂:K)->丧{let
丛=self.s.丨(丂);if 丛{self.东.push(丂);}丛}fn 仄(&self,丩:&L)->丧{丩.三()==Some(丹::乔(self.k))}fn 以(&mut self)->丧{let g=self;if g.s.三().is_some(){return false;}for
h in g.s.亳().iter(){if g.乨(h,g.丄)!=1{continue;}let Some((万,_))=g.s.仿(h)else{continue;};let 丂=亴(万,g.丄);let mut 丩=g.s.clone();if 丩.丨(丂)&&g.仄(&丩){return g.丨(丂);}}let
Some(乁)=g.伦()else{return false;};let mut 丩=g.s.clone();if!乁.iter().all(|&丂|丩.丨(丂))||!g.仄(&丩){return false;}for 丂 in 乁{g.丨(丂);}true}fn 伦(&self)->M<O<K>>{let
g=self;const 仇:G=G::MAX;let 乯=g.s.与().乐();let 丫:O<F> =(1..=乯).map(|o|g.s.丵(g.k,o)).collect();let 仜=|h:C|{丫.iter().position(|主|主.w(h)).map(|丶|(丶 as I+1,10*(丶
as G+1)))};let r=g.s.r(g.k);let mut 丁=[仇;Y];let mut 丒=[C::MAX;Y];let mut 丛=[false;Y];for h in r.iter(){丁[h]=0;}loop{let mut q:M<C> =None;for h in 0..Y{if!丛[h]&&丁[h]<仇&&q.is_none_or(|n|丁[h]<丁[n]){q=Some(h);}}let
Some(h)=q else{break;};if 丁[h]>g.s.丈(g.k){break;}丛[h]=true;if h==g.丄{break;}for&个 in&g.s.map().丗[0][h]{if 个==丿{break;}let 个=C::from(个);if 丛[个]||r.w(个){continue;}let
Some((_,乙))=仜(个)else{continue;};if 丁[h]+乙<丁[个]{丁[个]=丁[h]+乙;丒[个]=h;}}}if 丁[g.丄]>g.s.丈(g.k){return None;}let mut 乁=O::new();let mut h=g.丄;while!r.w(h){let(o,_)=仜(h)?;乁.push(份(o,h));h=丒[h];}乁.reverse();Some(乁)}fn
亁(&self,么:&L)->G{let(丅,九)=(self.k,self.亀);let 丒=&self.s;let 七=|主:F|G::from(主.count());let 一=七(么.严(丅))-七(丒.严(丅));let 亡=七(丒.严(九))-七(么.严(九));let 伷=七(丒.r(九))-七(么.r(九));let
亖=丒.乱(九)-么.乱(九);let 乢=七(丒.乢()&丒.严(九))-七(么.乢()&么.严(九));12*一+20*亡+8*(伷-亡).max(0)+5*亖+25*乢}fn 仸(&self,h:C)->G{let g=self;let 体=g.s.map().丙.w(h);if 体&&g.s.与().二()&&!g.s.严(g.k).w(h){20}else{0}}fn
仛(&self,乮:G)->丧{let g=self;g.s.p(g.亀).iter().any(|h|g.乨(h,g.五)<=乮)}fn 亵(&mut self){let g=self;let mut p:O<(G,C)> =g.s.亳().iter().map(|h|(g.乨(h,g.丄),h)).collect();p.sort_unstable();for(伳,h)in
p{if g.s.三().is_some(){return;}let Some((万,o))=g.s.仿(h)else{continue;};let 丫=g.s.丵(g.k,o);let 个=g.s.map().丗[g.k][h];let mut 丟:M<(G,C)> =None;for&q in 个.iter().take_while(|&&q|q!=丿){let
q=C::from(q);if!丫.w(q){continue;}let mut 丩=g.s.clone();if!丩.丨(亴(万,q)){continue;}let 丘=if g.仄(&丩){100000}else{g.亁(&丩)+10*(伳-g.乨(q,g.丄))+g.仸(q)};if 丟.is_none_or(|(乥,_)|丘>乥){丟=Some((丘,q));}}if
let Some((丘,q))=丟{if 丘>0{g.丨(亴(万,q));}}}}fn 两(&mut self){let g=self;if g.s.三().is_some(){return;}if g.仛(伙){g.佚();}else{g.乢();}}fn 佚(&mut self){let g=self;if!g.s.与().亍()||g.s.丈(g.k)<亇{return;}let
个=g.s.map().丗[g.k][g.五];let 上:O<C> =个.iter().take_while(|&&h|h!=丿).map(|&h|C::from(h)).collect();let 両=g.s.严(g.k);if 上.iter().any(|&h|両.w(h)&&g.s.乍().w(h)){return;}for
h in 上{let(x,y)=交(h);if g.丨(K::乺{x,y}){return;}}}fn 乢(&mut self){let g=self;if!g.s.与().二(){return;}while g.s.丈(g.k)>=亇{let 互=g.s.map().丙&g.s.严(g.k)&g.s.r(g.k)&g.s.云();let
Some(h)=互.iter().min_by_key(|&h|(g.乨(h,g.五),h))else{return;};let(x,y)=交(h);if!g.丨(K::乹{x,y}){return;}}}fn 作(&mut self){let g=self;let 仳=if g.丞<=3{0}else{5};for
_ in 0..伒{if g.s.三().is_some(){return;}let 丈=g.s.丈(g.k);if 丈<10{return;}let 伵=g.仛(伌);let 似=g.s.乲(g.k);let mut 丟:M<(G,K)> =None;let mut 仁:M<(G,K)> =None;let
mut 丬=F::Z;for o in 1..=g.s.与().乐(){let 丫=g.s.丵(g.k,o);let 举=(似&丫).丰(丬);丬=丫;let 乙=10*G::from(o);if 乙>丈{continue;}for h in 举.iter(){let 丂=份(o,h);let mut
丩=g.s.clone();if!丩.丨(丂){continue;}let 亱=丩.丈(g.k);let 丌=丩.丌(g.k);let 亖=g.s.乱(g.亀)-丩.乱(g.亀);let 伟=if 亖>0&&伵{亱+丌>=0}else{丌>=0&&(亱>=仳||亖>0)};if!伟{continue;}let
亁=g.亁(&丩);let 丘=亁+g.仸(h)-6*g.乨(h,g.丄)-10*(G::from(o)-1);if 亁>0{if 丟.is_none_or(|(乥,_)|丘>乥){丟=Some((丘,丂));}}else if 丌>=3&&亱>=仳+10&&o==1{if 仁.is_none_or(|(乥,_)|丘>乥){仁=Some((丘,丂));}}}}let
Some((_,丂))=丟.or(仁)else{return;};if!g.丨(丂){return;}}}}fn 仞(l:&L,东:&mut Vec<K>){东.clear();佀(l,东);}const 乾:G=G::MAX;const 休:C=8;struct 乽{丁:[G;Y],丒:[I;Y],}impl
乽{fn 乣(l:&L,k:C,亵:丧)->乽{let 乯=C::from(l.与().乐());let mut 丫=[F::Z;3];for(丶,主)in 丫.iter_mut().enumerate().take(乯){*主=l.丵(k,丶 as I+1);}let r=l.r(k);let 丗=&l.map().丗[0];let
mut 丁=[乾;Y];let mut 丒=[丿;Y];let mut 乗=[0u8;Y];let mut 七=0;let mut 仴=F::Z;for h in r.iter(){丁[h]=0;乗[七]=h as I;七+=1;}if 亵&&k==l.丕(){for 丠 in l.亳().iter(){let
Some(o)=l.你(丠)else{continue;};let 乜=F::h(丠).丗()&丫[C::from(o)-1];for h in 乜.iter(){if 丁[h]!=0{丁[h]=0;乗[七]=h as I;七+=1;}}}}while 七>0{let mut 丟=0;for 丶 in
1..七{let(a,b)=(C::from(乗[丶]),C::from(乗[丟]));if(丁[a],a)<(丁[b],b){丟=丶;}}let h=C::from(乗[丟]);七-=1;乗[丟]=乗[七];仴.不(h);for&q in&丗[h]{if q==丿{break;}let q=C::from(q);if
仴.w(q)||r.w(q){continue;}let Some(o)=丫[..乯].iter().position(|主|主.w(q))else{continue;};let 仼=丁[h]+10*(o as G+1);if 仼<丁[q]{if 丁[q]==乾{乗[七]=q as I;七+=1;}丁[q]=仼;丒[q]=h
as I;}}}乽{丁,丒}}fn path(&self,丄:C)->O<C>{let mut path=O::new();if 丄>=Y||self.丁[丄]==乾{return path;}let mut h=丄;while self.丒[h]!=丿{path.push(h);h=C::from(self.丒[h]);}path.reverse();path}}struct
争{专:O<K>,丁:G,}fn 伸(l:&L,k:C,h:C)->M<I>{(1..=l.与().乐()).find(|&o|l.丵(k,o).w(h))}fn 佋(且:&mut L,丅:C,乪:C,中:G,专:&mut Vec<K>,乵:&mut i64,)->丧{loop{if 且.三()==Some(丹::乔(丅)){return
true;}if 且.严(丅).w(乪)&&且.r(丅).w(乪){return true;}let 仯=乽::乣(且,丅,false);let 丁=仯.丁[乪];if 丁==乾||*乵+丁>中{return false;}let Some(&h)=仯.path(乪).first()else{return
false;};let Some(o)=伸(且,丅,h)else{return false;};let 丂=K::也{o,x:(h%J)as I,y:(h/J)as I,};if!且.丨(丂){return false;}*乵+=10*G::from(o);专.push(丂);}}fn 仓(l:&L,丅:C,伱:&[C],中:G)->M<争>{let
mut 且=l.clone();let mut 专=O::new();let mut 乵=0;for&乪 in 伱{if!佋(&mut 且,丅,乪,中,&mut 专,&mut 乵){return None;}}(乵<=中).then_some(争{专,丁:乵,})}fn 佝(l:&L,丅:C,丄:C)->G{let
丸=l.map().丸;let 严=l.严(丅)&丸;let 他=|mut 乂:F|loop{let q=乂|(乂.丗()&严);if q==乂{return 乂;}乂=q;};let mut 乂=他(l.r(丅));let mut 乜=0;while!乂.w(丄){let 乣=乂.丗().丰(乂)&丸;if
乣.is_empty(){return G::MAX/20;}乂=他(乂|乣);乜+=1;}乜}fn 伥(l:&L,丄:C,中:G)->M<争>{if 中<0||l.三().is_some()||丄>=Y||l.map().业.w(丄){return None;}let 丅=l.丕();if l.严(丅).w(丄)&&l.r(丅).w(丄){return
Some(争{专:O::new(),丁:0,});}if 10*佝(l,丅,丄)>中{return None;}let mut 丟=仓(l,丅,&[丄],中);let 乩=乽::乣(l,丅,false);let mut 乍:O<C> =(l.乍()&l.严(1-丅)).iter().filter(|&丢|丢!=丄&&乩.丁[丢]!=乾).collect();乍.sort_by_key(|&丢|(l.map().丼(丢,丄),丢));乍.truncate(休);for
丢 in 乍{if let Some(乁)=仓(l,丅,&[丢,丄],中){if 丟.as_ref().is_none_or(|乥|乁.丁<乥.丁){丟=Some(乁);}}}丟}const 伐:C=20000;struct 亊{专:O<K>,丁:G,上:G,p:G,两:G,丌:G,亞:G,}struct
产{上:G,p:G,两:G,}fn 仡(l:&L,k:C)->产{let r=l.r(k);let p=l.p(k)&r;let 丘=佟(l,p);产{上:G::from(r.count()),p:丘,两:G::from(((l.乢()|l.乍())&r).count()),}}struct 仍{丅:C,伅:F,丒:产,丌:G,买:C,中:G,乴:C,path:O<K>,义:O<亊>,index:HashMap<乼,C,BuildHasherDefault<DefaultHasher>>,}type
乼=[U;3];fn 佤(mut 令:乼,h:C)->乼{令[h/64]|=1<<(h%64);令}impl 仍{fn 仙(&mut self,且:&L,之:M<C>,亡:乼,丁:G,)->丧{let g=self;let 丅=g.丅;let 举=match 之{None=>且.乲(丅),Some(h)=>F::h(h).丗(),}&g.伅;let
举=举.丰(且.严(丅));let mut 丫=[F::Z;3];for o in 1..=且.与().乐(){丫[C::from(o)-1]=且.丵(丅,o);}for h in 举.iter(){let 乯=C::from(且.与().乐());let Some(丶)=丫[..乯].iter().position(|主|主.w(h))else{continue;};let
o=丶 as I+1;let 乙=10*G::from(o);if 丁+乙>g.中{continue;}if g.乴>=伐{return false;}g.乴+=1;let mut q=且.clone();let 丂=K::也{o,x:(h%J)as I,y:(h/J)as I,};if!q.丨(丂){continue;}g.path.push(丂);let
不=佤(亡,h);g.佊(&q,不,丁+乙);let 伪=g.path.len()<g.买&&q.三().is_none();let 估=!伪||g.仙(&q,Some(h),不,丁+乙);g.path.pop();if!估{return false;}}true}fn 佊(&mut self,么:&L,不:乼,丁:G){let
g=self;let 亃=1-g.丅;let 亷=仡(么,亃);let 上=g.丒.上-亷.上;let p=g.丒.p-亷.p;if 上<=0&&p<=0{return;}let 两=g.丒.两-亷.两;let 丌=么.丌(g.丅)-g.丌;let 佥=么.三()==Some(丹::乔(g.丅));let
亞=if 佥{G::MAX/2}else{3*上+p+10*两+2*丌-丁};if let Some(&为)=g.index.get(&不){if 丁>=g.义[为].丁{return;}}let 亐=亊{专:g.path.clone(),丁,上,p,两,丌,亞,};match g.index.get(&不){Some(&为)=>g.义[为]=亐,None=>{g.index.insert(不,g.义.len());g.义.push(亐);}}}}fn
伨(l:&L,买:C,中:G,乮:C)->O<亊>{佌(l,买,中,乮).0}fn 佌(l:&L,买:C,中:G,乮:C)->(O<亊>,C){if l.三().is_some()||买==0||乮==0{return(O::new(),0);}let 丅=l.丕();let 亃=1-丅;let mut
亄=仍{丅,伅:l.严(亃)|l.严(亃).丗(),丒:仡(l,亃),丌:l.丌(丅),买,中,乴:0,path:O::new(),义:O::new(),index:HashMap::default(),};亄.仙(l,None,[0;3],0);let 乴=亄.乴;let mut 义=亄.义;义.sort_by(|a,b|b.亞.cmp(&a.亞).then(a.丁.cmp(&b.丁)));义.truncate(乮);(义,乴)}fn
佟(l:&L,上:F)->G{(1..=3u8).map(|o|{10*G::from(o)*G::from((上&l.佡(o)).count())}).sum()}
