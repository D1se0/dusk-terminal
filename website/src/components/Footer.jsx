import { REPO, RELEASES } from '../data/content.jsx';
import { useInView } from '../hooks.js';

export default function Footer() {
  const [ref, seen] = useInView();
  return (
    <footer ref={ref} className={`rv ${seen ? 'in' : ''}`}>
      <div className="wrap">
        <div className="big" aria-label="exit 0">exit&nbsp;0<span className="blk" /></div>
        <div className="links">
          <a href={REPO}>GitHub</a>
          <a href={RELEASES}>Descargas</a>
          <a href={`${REPO}/issues`}>Issues</a>
          <a href={`${REPO}/blob/main/README.md`}>README</a>
          <a href="#inicio">Volver arriba ↑</a>
        </div>
        <small>Dusk · Hecho en Rust · Licencia MIT · Mantenido por D1se0</small>
      </div>
    </footer>
  );
}
