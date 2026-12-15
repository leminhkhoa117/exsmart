import { forwardRef, useEffect, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../styles/tokens.stylex.js';
import AuthShell from '../components/AuthShell.jsx';
import GoogleAuthButton from '../components/GoogleAuthButton.jsx';
import { Alert, Button, Field, Spinner } from '../components/ui.jsx';
import { useAuth } from '../hooks/useAuth.jsx';
import { registerSchema } from '../lib/schemas.js';
import { fetchAuthProviders } from '../api/auth.js';
import { getErrorMessage } from '../api/client.js';
import { passwordStrength } from '@shared/security/password.js';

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
  link: {
    fontWeight: 700,
    color: sketch.ink,
    textDecorationLine: 'underline',
    textDecorationColor: sketch.red,
    textDecorationThickness: 2,
    textUnderlineOffset: 3,
    ':hover': { textDecorationColor: sketch.ink },
  },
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
  strengthWrap: { marginTop: 6 },
  strengthBars: { display: 'flex', gap: 4 },
  strengthBar: { height: 6, flexGrow: 1, flexBasis: 0, borderRadius: 999, backgroundColor: sketch.surface2 },
  strength1: { backgroundColor: sketch.red },
  strength2: { backgroundColor: sketch.yellow },
  strength3: { backgroundColor: sketch.blue },
  strength4: { backgroundColor: sketch.green },
  strengthLabel: { marginTop: 4, marginBottom: 0, fontSize: 12, lineHeight: 1.5, color: sketch.inkSoft },
});

const STRENGTH_TONES = [null, styles.strength1, styles.strength2, styles.strength3, styles.strength4];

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

function PasswordStrength({ value, context }) {
  const { score, label } = passwordStrength(value, context);
  return (
    <div {...stylex.props(styles.strengthWrap)}>
      <div {...stylex.props(styles.strengthBars)} aria-hidden="true">
        {[0, 1, 2, 3].map((index) => (
          <span
            key={index}
            {...stylex.props(styles.strengthBar, index < score ? STRENGTH_TONES[score] : null)}
          />
        ))}
      </div>
      <p {...stylex.props(styles.strengthLabel)}>Độ mạnh: {label}</p>
    </div>
  );
}

export default function Register() {
  const { register: signUp, user, loading } = useAuth();
  const navigate = useNavigate();
  const [showPassword, setShowPassword] = useState(false);
  const {
    register,
    handleSubmit,
    watch,
    formState: { errors, isSubmitting },
    setError,
  } = useForm({ resolver: zodResolver(registerSchema) });

  const providersQuery = useQuery({
    queryKey: ['auth-providers'],
    queryFn: fetchAuthProviders,
    staleTime: 5 * 60_000,
    retry: 0,
  });
  const googleEnabled = Boolean(providersQuery.data?.google);
  const email = watch('email');
  const name = watch('name');
  const password = watch('password');

  useEffect(() => {
    if (!loading && user) navigate('/dashboard', { replace: true });
  }, [user, loading, navigate]);

  const onSubmit = async (values) => {
    try {
      const { confirmPassword: _confirm, ...payload } = values;
      await signUp(payload);
      navigate('/settings', { replace: true });
    } catch (error) {
      setError('root', { message: getErrorMessage(error, 'Đăng ký thất bại') });
    }
  };

  return (
    <AuthShell
      title="Tạo tài khoản"
      subtitle="Bắt đầu lưu dữ liệu cơ thể và kết quả tính toán của bạn."
      footer={
        <>
          Đã có tài khoản?{' '}
          <Link {...stylex.props(styles.link)} to="/login">
            Đăng nhập
          </Link>
        </>
      }
    >
      <div {...stylex.props(styles.stack)}>
        {errors.root?.message && <Alert tone="danger">{errors.root.message}</Alert>}

        {googleEnabled && (
          <>
            <GoogleAuthButton label="Đăng ký bằng Google" />
            <div {...stylex.props(styles.divider)}>
              <span aria-hidden="true" {...stylex.props(styles.dividerLine)} />
              hoặc
              <span aria-hidden="true" {...stylex.props(styles.dividerLine)} />
            </div>
          </>
        )}

        <form onSubmit={handleSubmit(onSubmit)} {...stylex.props(styles.form)} noValidate>
          <Field label="Họ tên" error={errors.name?.message}>
            <input className={INPUT_CLASS} autoComplete="name" placeholder="Nguyễn Văn A" {...register('name')} />
          </Field>

          <Field label="Email" error={errors.email?.message}>
            <input
              className={INPUT_CLASS}
              type="email"
              autoComplete="email"
              placeholder="ban@email.com"
              {...register('email')}
            />
          </Field>

          <div>
            <Field
              label="Mật khẩu"
              hint="Tối thiểu 10 ký tự, có chữ cái và chữ số. Không dùng lại mật khẩu ở nơi khác."
              error={errors.password?.message}
            >
              <PasswordInput
                show={showPassword}
                onToggle={() => setShowPassword((value) => !value)}
                autoComplete="new-password"
                placeholder="••••••••"
                {...register('password')}
              />
            </Field>
            <PasswordStrength value={password} context={{ email, name }} />
          </div>

          <Button type="submit" className="w-full" disabled={isSubmitting}>
            {isSubmitting ? <Spinner className="h-4 w-4" /> : null}
            Tạo tài khoản
          </Button>

          <p {...stylex.props(styles.help)}>
            Dữ liệu cơ thể là dữ liệu nhạy cảm. Mật khẩu được băm bằng bcrypt, phiên đăng nhập nằm trong
            cookie httpOnly và bạn có thể xóa toàn bộ dữ liệu bất cứ lúc nào.
          </p>
        </form>
      </div>
    </AuthShell>
  );
}
