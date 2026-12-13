// Kiem tra ranh gioi module + kich thuoc file (Strategy muc 5).
// - Khong file nao trong server/src vuot 600 dong (vuot thi tach module).
// - Khong ton tai thu muc legacy/ (code cu chi o git history tren main).
// - Khong con file JS trong server (server gio la Rust).
import { readdirSync, existsSync, readFileSync } from 'node:fs';
import { join, extname } from 'node:path';

const root = process.cwd();
const failures = [];

if (existsSync(join(root, 'legacy')) || existsSync(join(root, 'server', 'legacy'))) {
  failures.push('Ton tai thu muc legacy/ - strategy cam giu code cu trong cay');
}

function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, entry.name);
    if (entry.isDirectory()) walk(p);
    else {
      const ext = extname(entry.name);
      if (ext === '.js' || ext === '.mjs') failures.push('Con file JS trong server (chi duoc dung tieng Rust): ' + p);
      if (ext === '.rs') {
        const lines = readFileSync(p, 'utf8').split('\n').length;
        if (lines > 600) failures.push('File vuot 600 dong (' + lines + '): ' + p);
      }
    }
  }
}
walk(join(root, 'server', 'src'));

if (failures.length) {
  console.error(failures.join('\n'));
  process.exit(1);
}
console.log('bounds OK');
