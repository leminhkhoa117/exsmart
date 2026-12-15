import { forwardRef, useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router-dom';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../styles/tokens.stylex.js';
import AuthShell from '../components/AuthShell.jsx';
import { Alert, Button, Field, Spinner } from '../components/ui.jsx';
import { resetPasswordSchema } from '../lib/schemas.js';
import { resetPasswordRequest } from '../api/auth.js';
import { getErrorMessage } from '../api/client.js';

const INPUT_CLASS =
  'input focus-visible:outline focus-visible:outline-[3px] focus-visible:outline-offset-2 focus-visible:outline-[#1e1d1b] dark:focus-visible:outline-[#ffd84d]';
const PASSWORD_INPUT_CLASS = INPUT_CLASS + ' pr-16';

const styles = stylex.create({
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

export default function ResetPassword() {
  const [searchParams] = useSearchParams();
  const token = searchParams.get('token') || '';
  const navigate = useNavigate();
  const [showPassword, setShowPassword] = useState(false);
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
    setError,
  } = useForm({ resolver: zodResolver(resetPasswordSchema) });

  const onSubmit = async (values) => {
    try {
      await resetPasswordRequest({ token, newPassword: values.newPassword });
      navigate('/login?reset=1', { replace: true });
    } catch (error) {
      setError('root', { message: getErrorMessage(error, 'Đặt lại mật khẩu thất bại') });
    }
  };

  return (
    <AuthShell
      title="Đặt lại mật khẩu"
      subtitle="Chọn mật khẩu mới cho tài khoản của bạn. Tất cả thiết bị khác sẽ bị đăng xuất."
      footer={
        <>
          <Link {...stylex.props(styles.link)} to="/login">
            Quay lại đăng nhập
          </Link>
        </>
      }
    >
      {!token ? (
        <Alert tone="danger">
          Link đặt lại mật khẩu không hợp lệ. Hãy{' '}
          <Link {...stylex.props(styles.link)} to="/forgot-password">
            yêu cầu link mới
          </Link>
          .
        </Alert>
      ) : (
        <form onSubmit={handleSubmit(onSubmit)} {...stylex.props(styles.form)} noValidate>
          {errors.root?.message && <Alert tone="danger">{errors.root.message}</Alert>}
          <Field
            label="Mật khẩu mới"
            hint="Tối thiểu 10 ký tự, có chữ cái và chữ số."
            error={errors.newPassword?.message}
          >
            <PasswordInput
              show={showPassword}
              onToggle={() => setShowPassword((value) => !value)}
              autoComplete="new-password"
              placeholder="••••••••"
              {...register('newPassword')}
            />
          </Field>
          <Field label="Nhập lại mật khẩu mới" error={errors.confirmPassword?.message}>
            <input
              className={INPUT_CLASS}
              type={showPassword ? 'text' : 'password'}
              autoComplete="new-password"
              placeholder="••••••••"
              {...register('confirmPassword')}
            />
          </Field>
          <Button type="submit" className="w-full" disabled={isSubmitting}>
            {isSubmitting ? <Spinner className="h-4 w-4" /> : null}
            Đặt lại mật khẩu
          </Button>
        </form>
      )}
    </AuthShell>
  );
}
