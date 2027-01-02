import { Link } from 'react-router-dom';
import { Icon } from '../../components/ui.jsx';
import './HeroIntro.css';

export default function HeroIntro({ user, start, busy, primaryLabel }) {
  return (
    <div className="hero-intro">
      <p className="hero-intro__note">phòng gym × phòng lab, bằng chứng thật</p>
      <h1 className="hero-intro__title">
        Tập không<br />
        đoán mò.<br />
        <span className="hero-intro__cue">
          Tập có
          <svg aria-hidden="true" viewBox="0 0 50 44" fill="none" stroke="currentColor" strokeWidth="4" strokeLinecap="round">
            <path d="M5 24Q9 14 10 4M17 30Q28 18 36 13M24 40Q33 37 47 38" />
          </svg>
        </span><br />
        <span className="hero-intro__marked">
          khoa học.
          <svg aria-hidden="true" viewBox="0 0 500 48" preserveAspectRatio="none">
            <path fill="#ffd84d" d="M3 12Q140 4 258 8L490 2 486 6 500 5 494 31 497 35Q290 34 197 40L8 46 11 42 0 43 5 21Z" />
            <path fill="none" stroke="#ffd84d" strokeWidth="2" d="M22 8Q240 2 462 1M114 46Q340 36 485 39" />
          </svg>
        </span>
      </h1>
      <p className="hero-intro__body">
        Với Exsmart, bạn có thể đọc nghiên cứu, tính chỉ số cơ thể, lên giáo án và theo dõi tiến độ tập luyện.
      </p>
      <div className="hero-intro__actions">
        <button type="button" onClick={start} disabled={busy} aria-busy={busy}>
          {primaryLabel}
          <Icon name="arrowRight" className="h-5 w-5" />
        </button>
        <a href="#cach-tap">
          Xem cách tập
          <Icon name="chevronDown" className="h-5 w-5" />
        </a>
      </div>
      {!user && (
        <p className="mt-4 text-[13px] sm:hidden">
          Đã có tài khoản? <Link className="font-bold underline underline-offset-2" to="/login">Đăng nhập</Link>
        </p>
      )}
      {user?.onboardingRequired && (
        <p className="mt-4 flex items-start gap-2 font-mono text-[11.5px] font-bold uppercase tracking-[0.1em]">
          <span aria-hidden="true" className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-[#ff6b5a]" />
          Tài khoản mới: xem nhanh trang này trước khi vào Tổng quan.
        </p>
      )}
    </div>
  );
}
