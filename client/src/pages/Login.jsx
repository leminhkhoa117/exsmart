import { forwardRef, useEffect, useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../styles/tokens.stylex.js';
import AuthShell from '../components/AuthShell.jsx';
import GoogleAuthButton from '../components/GoogleAuthButton.jsx';
import { Alert, Button, Field, Spinner } from '../components/ui.jsx';
import { useAuth } from '../hooks/useAuth.jsx';
import { loginSchema } from '../lib/schemas.js';
import { fetchAuthProviders } from '../api/auth.js';
import { getErrorMessage } from '../api/client.js';

const OAUTH_ERRORS = {
  denied: 'Bạn đã huỷ đăng nhập Google.',
  invalid_state: 'Phiên đăng nhập Google không hợp lệ hoặc đã hết hạn. Vui lòng thử lại.',
  GOOGLE_NOT_CONFIGURED: 'Đăng nhập Google chưa được cấu hình trên máy chủ.',
  GOOGLE_EMAIL_UNVERIFIED: 'Email Google chưa được xác minh nên không thể đăng nhập.',
  GOOGLE_TOKEN_FAILED: 'Google không xác nhận được phiên đăng nhập. Vui lòng thử lại.',
  GOOGLE_PROFILE_FAILED: 'Không đọc được thông tin tài khoản Google. Vui lòng thử lại.',
  failed: 'Đăng nhập Google thất bại. Vui lòng thử lại hoặc dùng email/mật khẩu.',
};

const INPUT_CLASS =
  'input focus-visible:outline focus-visible:outline-[3px] focus-visible:outline-offset-2 focus-visible:outline-[#1e1d1b] dark:focus-visible:outline-[#ffd84d]';
const PASSWORD_INPUT_CLASS = INPUT_CLASS + ' pr-16';

const styles = stylex.create({
  stack: { display: 'flex', flexDirection: 'column', gap: 16 },
  divider: {
    display: 'flex',
    alignItems: 'center',
    gap: 12,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 600,
    textTransform: 'uppercase',
    letterSpacing: '0.12em',
    color: sketch.inkMuted,
  },
  dividerLine: { flexGrow: 1, height: 2, borderRadius: 999, backgroundColor: sketch.lineSoft },
  form: { display: 'flex', flexDirection: 'column', gap: 16 },
  options: {
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    columnGap: 12,
    marginTop: -4,
  },
  remember: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 8,
    minHeight: 44,
    cursor: 'pointer',
    userSelect: 'none',
    fontSize: 13,
    fontWeight: 500,
    color: sketch.inkSoft,
  },
  checkbox: {
    width: 18,
    height: 18,
    margin: 0,
    flexShrink: 0,
    cursor: 'pointer',
    accentColor: sketch.yellow,
  },
  link: {
    fontWeight: 700,
    color: sketch.ink,
    textDecorationLine: 'underline',
    textDecorationColor: sketch.red,
    textDecorationThickness: 2,
    textUnderlineOffset: 3,
    ':hover': { textDecorationColor: sketch.ink },
  },
  linkAction: { display: 'inline-flex', alignItems: 'center', minHeight: 44 },
  help: { margin: 0, textAlign: 'center', fontSize: 12, lineHeight: 1.6, color: sketch.inkSoft },
  passwordWrap: { position: 'relative' },
  toggle: {
    position: 'absolute',
    top: 0,
    bottom: 0,
    right: 0,
    display: 'inline-flex',
    alignItems: 'center',
    justifyContent: 'center',
    minWidth: 44,
    paddingLeft: 12,
    paddingRight: 12,
    borderStyle: 'none',
    backgroundColor: 'transparent',
    cursor: 'pointer',
    fontFamily: sketch.fontSans,
    fontSize: 12,
    fontWeight: 700,
    color: sketch.inkSoft,
    ':hover': { color: sketch.ink },
  },
});

/** Ô mật khẩu có nút hiện/ẩn; forwardRef để react-hook-form và Field gắn id/aria lên đúng <input>. */
const PasswordInput = forwardRef(function PasswordInput({ show, onToggle, ...props }, ref) {
  return (
    <div {...stylex.props(styles.passwordWrap)}>
      <input ref={ref} {...props} className={PASSWORD_INPUT_CLASS} type={show ? 'text' : 'password'} />
      <button
        type="button"
        onClick={onToggle}
        aria-label={show ? 'Ẩn mật khẩu' : 'Hiện mật khẩu'}
        aria-pressed={show}
        {...stylex.props(styles.toggle)}
      >
        {show ? 'Ẩn' : 'Hiện'}
      </button>
    </div>
  );
});

export default function Login() {
  const { login, user, loading } = useAuth();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const [remember, setRemember] = useState(true);
  const [showPassword, setShowPassword] = useState(false);
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
    setError,
  } = useForm({ resolver: zodResolver(loginSchema), defaultValues: { remember: true } });

  const providersQuery = useQuery({
    queryKey: ['auth-providers'],
    queryFn: fetchAuthProviders,
    staleTime: 5 * 60_000,
    retry: 0,
  });
  const googleEnabled = Boolean(providersQuery.data?.google);

  const oauthError = searchParams.get('oauth') === 'error' ? searchParams.get('reason') : '';
  const justReset = searchParams.get('reset') === '1';

  useEffect(() => {
    if (!loading && user) navigate('/dashboard', { replace: true });
  }, [user, loading, navigate]);

  const onSubmit = async (values) => {
    try {
      await login({ ...values, remember });
      navigate('/dashboard', { replace: true });
    } catch (error) {
      setError('root', { message: getErrorMessage(error, 'Đăng nhập thất bại') });
    }
  };

  return (
    <AuthShell
      title="Đăng nhập"
      subtitle="Tiếp tục theo dõi cơ thể và xây dựng kiến thức nền tảng của bạn."
      footer={
        <>
          Chưa có tài khoản?{' '}
          <Link {...stylex.props(styles.link)} to="/register">
            Đăng ký miễn phí
          </Link>
        </>
      }
    >
      <div {...stylex.props(styles.stack)}>
        {justReset && <Alert tone="success">Mật khẩu đã được đặt lại. Hãy đăng nhập bằng mật khẩu mới.</Alert>}
        {oauthError && <Alert tone="danger">{OAUTH_ERRORS[oauthError] || OAUTH_ERRORS.failed}</Alert>}
        {errors.root?.message && <Alert tone="danger">{errors.root.message}</Alert>}

        {googleEnabled && (
          <>
            <GoogleAuthButton remember={remember} />
            <div {...stylex.props(styles.divider)}>
              <span aria-hidden="true" {...stylex.props(styles.dividerLine)} />
              hoặc
              <span aria-hidden="true" {...stylex.props(styles.dividerLine)} />
            </div>
          </>
        )}

        <form onSubmit={handleSubmit(onSubmit)} {...stylex.props(styles.form)} noValidate>
          <Field label="Email" error={errors.email?.message}>
            <input
              className={INPUT_CLASS}
              type="email"
              autoComplete="email"
              placeholder="ban@email.com"
              {...register('email')}
            />
          </Field>

          <Field label="Mật khẩu" error={errors.password?.message}>
            <PasswordInput
              show={showPassword}
              onToggle={() => setShowPassword((value) => !value)}
              autoComplete="current-password"
              placeholder="••••••••"
              {...register('password')}
            />
          </Field>

          <div {...stylex.props(styles.options)}>
            <label {...stylex.props(styles.remember)}>
              <input
                type="checkbox"
                checked={remember}
                onChange={(event) => setRemember(event.target.checked)}
                {...stylex.props(styles.checkbox)}
              />
              Ghi nhớ đăng nhập
            </label>
            <Link to="/forgot-password" {...stylex.props(styles.link, styles.linkAction)}>
              Quên mật khẩu?
            </Link>
          </div>

          <Button type="submit" className="w-full" disabled={isSubmitting}>
            {isSubmitting ? <Spinner className="h-4 w-4" /> : null}
            Đăng nhập
          </Button>
          <p {...stylex.props(styles.help)}>
            Bỏ chọn “Ghi nhớ đăng nhập” nếu dùng máy chung: phiên sẽ kết thúc khi đóng trình duyệt.
          </p>
        </form>
      </div>
    </AuthShell>
  );
}
