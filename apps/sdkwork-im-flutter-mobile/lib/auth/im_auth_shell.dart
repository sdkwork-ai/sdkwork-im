import 'package:flutter/material.dart';

/// Host copy for the IM sign-in surface. The IAM capability package remains
/// locale-neutral and owns validation; IM supplies the surrounding branding and
/// the presentation copy in both product locales.
class ImAuthCopy {
  const ImAuthCopy._(this._isZh);

  final bool _isZh;

  static ImAuthCopy of(BuildContext context) =>
      Localizations.localeOf(context).languageCode == 'zh'
          ? const ImAuthCopy._(true)
          : const ImAuthCopy._(false);

  static const en = ImAuthCopy._(false);
  static const zh = ImAuthCopy._(true);

  bool get isZh => _isZh;

  String get appName => 'SDKWork IM';
  String get tagline => _isZh ? '安全、实时的团队沟通' : 'Secure, real-time team communication';
  String get signInTitle => _isZh ? '欢迎回来' : 'Welcome back';
  String get signInSubtitle =>
      _isZh ? '使用你的 SDKWork 账号登录，继续聊天与协作。' : 'Sign in with your SDKWork account to continue chatting and collaborating.';
  String get accountLabel =>
      _isZh ? '用户名、邮箱或手机号' : 'Username, email or phone';
  String get accountShortLabel => _isZh ? '邮箱或手机号' : 'Email or phone';
  String get passwordLabel => _isZh ? '密码' : 'Password';
  String get codeLabel => _isZh ? '验证码' : 'Verification code';
  String get signInAction => _isZh ? '登录' : 'Sign in';
  String get passwordMode => _isZh ? '密码登录' : 'Password';
  String get codeMode => _isZh ? '验证码登录' : 'Verification code';
  String get sendCode => _isZh ? '发送验证码' : 'Send code';
  String resendIn(int seconds) =>
      _isZh ? '$seconds 秒后重新发送' : 'Resend in ${seconds}s';
  String get forgotPassword => _isZh ? '忘记密码？' : 'Forgot password?';
  String get createAccount => _isZh ? '创建账号' : 'Create account';
  String get haveAccount => _isZh ? '已有账号？' : 'Already have an account?';
  String get noAccount => _isZh ? '还没有账号？' : 'New to SDKWork IM?';
  String get personal => _isZh ? '个人' : 'Personal';
  String get enterprise => _isZh ? '企业' : 'Enterprise';
  String get registerTitle => _isZh ? '创建你的账号' : 'Create your account';
  String get registerSubtitle => _isZh
      ? '注册个人账号，或创建企业组织并开始协作。'
      : 'Register a personal account, or create an enterprise organization.';
  String get orgNameLabel => _isZh ? '组织名称' : 'Organization name';
  String get confirmPasswordLabel =>
      _isZh ? '确认密码' : 'Confirm password';
  String get registerAction => _isZh ? '创建账号' : 'Create account';
  String get backToSignIn => _isZh ? '返回登录' : 'Back to sign in';
  String get forgotTitle => _isZh ? '重置密码' : 'Reset password';
  String get forgotSubtitle => _isZh
      ? '先通过验证码验证账号，然后设置新密码。'
      : 'Verify your account with a code, then choose a new password.';
  String get newPasswordLabel => _isZh ? '新密码' : 'New password';
  String get repeatNewPasswordLabel =>
      _isZh ? '再次输入新密码' : 'Repeat new password';
  String get setNewPasswordAction => _isZh ? '更新密码' : 'Update password';
  String get contextTitle => _isZh ? '选择登录身份' : 'Choose an account context';
  String get contextSubtitle => _isZh
      ? '该账号属于多个身份，请选择要继续的方式。'
      : 'This account belongs to multiple contexts. Choose how to continue.';
  String get personalAccount => _isZh ? '个人账号' : 'Personal account';
  String get certified => _isZh ? '已认证' : 'Certified';
  String get back => _isZh ? '返回' : 'Back';
  String get signOut => _isZh ? '退出登录' : 'Sign out';
  String get signedInAs => _isZh ? '当前登录' : 'Signed in as';
  String get footer => _isZh ? '由 SDKWork IAM 提供安全登录' : 'Protected by SDKWork IAM';
  String get accountRequired => _isZh ? '请输入账号。' : 'Enter your account.';
  String get passwordRequired => _isZh ? '请输入密码。' : 'Enter your password.';
  String get codeRequired => _isZh ? '请输入验证码。' : 'Enter the verification code.';
  String get codeUnavailable =>
      _isZh ? '该账号暂不支持验证码登录。' : 'Verification code login is not available for this account.';
  String get passwordTooShort =>
      _isZh ? '密码至少需要 8 个字符。' : 'The password must be at least 8 characters.';
  String get confirmMismatch =>
      _isZh ? '两次输入的密码不一致。' : 'The passwords do not match.';
  String get organizationNameRequired =>
      _isZh ? '请输入组织名称。' : 'Enter the organization name.';
  String get registerUnavailable =>
      _isZh ? '当前部署未开放注册。' : 'Registration is not available on this deployment.';
  String get registerChannelUnavailable =>
      _isZh ? '该账号类型无法注册。' : 'This account type cannot be registered.';
  String get codeSent => _isZh ? '验证码已发送。' : 'Verification code sent.';
  String get passwordUpdated =>
      _isZh ? '密码已更新，请使用新密码登录。' : 'Password updated. Sign in with your new password.';
  String get contextExpired =>
      _isZh ? '该登录请求已过期，请重新登录。' : 'This login request has expired. Sign in again.';
  String get showPassword => _isZh ? '显示密码' : 'Show password';
  String get hidePassword => _isZh ? '隐藏密码' : 'Hide password';
  String get copyright => _isZh ? 'SDKWork IM · 企业级即时通讯' : 'SDKWork IM · Enterprise messaging';
}

InputDecoration imAuthInputDecoration(
  BuildContext context, {
  required String label,
  IconData? prefixIcon,
  Widget? suffixIcon,
}) {
  final domain = Theme.of(context);
  final scheme = domain.colorScheme;
  final dark = domain.brightness == Brightness.dark;
  final fill = dark ? const Color(0xFF17283D) : const Color(0xFFF4F7FB);
  final borderColor = dark
      ? Colors.white.withValues(alpha: 0.09)
      : const Color(0xFF102033).withValues(alpha: 0.10);
  OutlineInputBorder outline(Color color, [double width = 1]) =>
      OutlineInputBorder(
        borderRadius: BorderRadius.circular(14),
        borderSide: BorderSide(color: color, width: width),
      );
  return InputDecoration(
    labelText: label,
    prefixIcon: prefixIcon == null
        ? null
        : Icon(prefixIcon, size: 20, color: scheme.onSurfaceVariant),
    suffixIcon: suffixIcon,
    filled: true,
    fillColor: fill,
    contentPadding:
        const EdgeInsets.symmetric(horizontal: 16, vertical: 16),
    border: outline(Colors.transparent),
    enabledBorder: outline(borderColor),
    focusedBorder: outline(scheme.primary, 1.6),
    errorBorder: outline(scheme.error, 1.2),
    focusedErrorBorder: outline(scheme.error, 1.6),
  );
}

ButtonStyle imAuthPrimaryButtonStyle(BuildContext context) {
  final scheme = Theme.of(context).colorScheme;
  return FilledButton.styleFrom(
    minimumSize: const Size.fromHeight(52),
    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
    textStyle: const TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
    backgroundColor: scheme.primary,
    foregroundColor: scheme.onPrimary,
  );
}

class ImAuthErrorBanner extends StatelessWidget {
  const ImAuthErrorBanner({super.key, required this.message});

  final String message;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Semantics(
      liveRegion: true,
      child: Container(
        width: double.infinity,
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
        decoration: BoxDecoration(
          color: scheme.error.withValues(alpha: 0.10),
          borderRadius: BorderRadius.circular(12),
          border: Border.all(color: scheme.error.withValues(alpha: 0.25)),
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Icon(Icons.error_outline_rounded, size: 18, color: scheme.error),
            const SizedBox(width: 10),
            Expanded(
              child: Text(
                message,
                style: TextStyle(
                  color: scheme.error,
                  fontSize: 13,
                  height: 1.35,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// Branded full-screen frame shared by every signed-out auth stage.
class ImAuthFrame extends StatelessWidget {
  const ImAuthFrame({
    super.key,
    required this.child,
    required this.copy,
  });

  final Widget child;
  final ImAuthCopy copy;

  @override
  Widget build(BuildContext context) {
    final dark = Theme.of(context).brightness == Brightness.dark;
    final gradient = dark
        ? const <Color>[
            Color(0xFF07111E),
            Color(0xFF0C2135),
            Color(0xFF103648),
          ]
        : const <Color>[
            Color(0xFF0B1D31),
            Color(0xFF12384A),
            Color(0xFF1A5B63),
          ];
    final cardColor =
        dark ? const Color(0xFF101E30) : const Color(0xFFFDFEFF);
    final cardBorder = dark
        ? Colors.white.withValues(alpha: 0.08)
        : Colors.white.withValues(alpha: 0.7);
    return Scaffold(
      backgroundColor: gradient.first,
      body: Container(
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: Alignment.topLeft,
            end: Alignment.bottomRight,
            colors: gradient,
          ),
        ),
        child: Stack(
          children: [
            Positioned(
              top: -110,
              right: -80,
              child: _GlowBlob(
                size: 300,
                color: const Color(0xFF34D3C8).withValues(alpha: 0.16),
              ),
            ),
            Positioned(
              bottom: -140,
              left: -100,
              child: _GlowBlob(
                size: 340,
                color: const Color(0xFF4D8BFF).withValues(alpha: 0.14),
              ),
            ),
            Positioned(
              top: 120,
              left: -60,
              child: _GlowBlob(
                size: 160,
                color: Colors.white.withValues(alpha: 0.05),
              ),
            ),
            SafeArea(
              child: Center(
                child: SingleChildScrollView(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 20,
                    vertical: 28,
                  ),
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 460),
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Row(
                          mainAxisAlignment: MainAxisAlignment.center,
                          children: [
                            Container(
                              width: 52,
                              height: 52,
                              decoration: BoxDecoration(
                                borderRadius: BorderRadius.circular(16),
                                gradient: const LinearGradient(
                                  begin: Alignment.topLeft,
                                  end: Alignment.bottomRight,
                                  colors: [
                                    Color(0xFF35D6C8),
                                    Color(0xFF2D8CFF),
                                  ],
                                ),
                                boxShadow: [
                                  BoxShadow(
                                    color: const Color(0xFF2D8CFF)
                                        .withValues(alpha: 0.35),
                                    blurRadius: 20,
                                    offset: const Offset(0, 8),
                                  ),
                                ],
                              ),
                              child: const Icon(
                                Icons.forum_rounded,
                                color: Colors.white,
                                size: 28,
                              ),
                            ),
                            const SizedBox(width: 14),
                            Flexible(
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  Text(
                                    copy.appName,
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    style: const TextStyle(
                                      color: Colors.white,
                                      fontSize: 24,
                                      fontWeight: FontWeight.w700,
                                      letterSpacing: 0.2,
                                    ),
                                  ),
                                  const SizedBox(height: 2),
                                  Text(
                                    copy.tagline,
                                    maxLines: 2,
                                    overflow: TextOverflow.ellipsis,
                                    style: TextStyle(
                                      color:
                                          Colors.white.withValues(alpha: 0.72),
                                      fontSize: 13,
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 26),
                        Container(
                          width: double.infinity,
                          padding: const EdgeInsets.all(24),
                          decoration: BoxDecoration(
                            color: cardColor,
                            borderRadius: BorderRadius.circular(28),
                            border: Border.all(color: cardBorder),
                            boxShadow: [
                              BoxShadow(
                                color: Colors.black.withValues(alpha: 0.22),
                                blurRadius: 40,
                                offset: const Offset(0, 18),
                              ),
                            ],
                          ),
                          child: child,
                        ),
                        const SizedBox(height: 18),
                        Row(
                          mainAxisAlignment: MainAxisAlignment.center,
                          children: [
                            Icon(
                              Icons.verified_user_outlined,
                              size: 14,
                              color: Colors.white.withValues(alpha: 0.62),
                            ),
                            const SizedBox(width: 6),
                            Flexible(
                              child: Text(
                                copy.footer,
                                style: TextStyle(
                                  color: Colors.white.withValues(alpha: 0.62),
                                  fontSize: 12,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _GlowBlob extends StatelessWidget {
  const _GlowBlob({required this.size, required this.color});

  final double size;
  final Color color;

  @override
  Widget build(BuildContext context) {
    return IgnorePointer(
      child: Container(
        width: size,
        height: size,
        decoration: BoxDecoration(
          shape: BoxShape.circle,
          gradient: RadialGradient(
            colors: [color, color.withValues(alpha: 0)],
          ),
        ),
      ),
    );
  }
}

/// Small top strip used on the signed-in surface.
class ImSignedInStrip extends StatelessWidget {
  const ImSignedInStrip({
    super.key,
    required this.copy,
    required this.userId,
    required this.tenantId,
    required this.organizationId,
    required this.onSignOut,
  });

  final ImAuthCopy copy;
  final String userId;
  final String tenantId;
  final String organizationId;
  final Future<void> Function() onSignOut;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final surface = scheme.surfaceContainerLow;
    return Material(
      color: surface,
      child: SafeArea(
        bottom: false,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(16, 10, 10, 10),
          child: Row(
            children: [
              Container(
                width: 34,
                height: 34,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: scheme.primary.withValues(alpha: 0.12),
                ),
                child: Icon(Icons.person_rounded, size: 18, color: scheme.primary),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      '${copy.signedInAs} $userId',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(
                        fontSize: 13,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                    Text(
                      'tenant $tenantId · org $organizationId',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 11,
                        color: scheme.onSurfaceVariant,
                      ),
                    ),
                  ],
                ),
              ),
              TextButton.icon(
                onPressed: onSignOut,
                icon: const Icon(Icons.logout_rounded, size: 16),
                label: Text(copy.signOut),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
