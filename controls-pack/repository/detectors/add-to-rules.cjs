// node add-to-rules.cjs RULES_DIR : puts each NAME.toml here before the closing +++ of RULES_DIR/NAME.md, and before [probe].
const fs=require('fs'),path=require('path');const dir=process.argv[2];
for(const f of fs.readdirSync(__dirname).filter(f=>f.endsWith('.toml'))){
 const p=path.join(dir,f.replace('.toml','.md'));const raw=fs.readFileSync(p,'utf8');const crlf=raw.includes('\r\n');
 let s=raw.replace(/\r\n/g,'\n');const add=fs.readFileSync(path.join(__dirname,f),'utf8').replace(/\r\n/g,'\n').trimEnd();
 const name=add.match(/^name = "(.*)"$/m)[1];if(s.includes(`name = "${name}"`)){console.error('ALREADY',p);process.exit(1)}
 const probe=s.indexOf('\n[probe]\n');const at=probe>0?probe+1:s.indexOf('\n+++\n',4)+1;if(at<1){console.error('ANCHOR',p);process.exit(1)}
 s=s.slice(0,at)+(s[at-2]==='\n'?'':'\n')+add+'\n'+(probe>0?'\n':'')+s.slice(at);fs.writeFileSync(p,crlf?s.replace(/\n/g,'\r\n'):s);console.log('added',name);}
