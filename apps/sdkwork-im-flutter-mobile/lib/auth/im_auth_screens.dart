import 'dart:async';

import 'package:flutter/material.dart';
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';

import 'im_auth_shell.dart';

class _Choice {
  const _Choice(this.value, this.label);

  final String value;
  final String label;
}

class _SegmentedControl extends StatelessWidget {
  const _SegmentedControl({
    required this.options,
    required this.selected,
    required this.onChanged,
  });

  final List<_Choice> options;
  final String selected;
  final ValueChanged<String> onChanged;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Container(
      padding: const EdgeInsets.all(4),
      decoration: BoxDecoration(
        color: dark
            ? Colors.white.withValues(alpha: 0.06)
            : const Color(0xFFF1F5FA),
        borderRadius: BorderRadius.circular(14),
      ),
      child: Row(
        children: [
          for (final option in options)
            Expanded(
              child: Semantics(
                button: true,
                selected: selected == option.value,
                label: option.label,
                child: InkWell(
                  borderRadius: BorderRadius.circular(10),
                  onTap: () => onChanged(option.value),
                  child: AnimatedContainer(
                    duration: const Duration(milliseconds: 180),
                    padding: const EdgeInsets.symmetric(vertical: 11),
                    decoration: BoxDecoration(
                      color: selected == option.value
                          ? (dark
                              ? scheme.primaryContainer
                              : Colors.white)
                          : Colors.transparent,
                      borderRadius: BorderRadius.circular(10),
                      boxShadow: selected == option.value
                          ? [
                              BoxShadow(
                                color: Colors.black.withValues(alpha: 0.08),
                                blurRadius: 10,
                                offset: const Offset(0, 3),
                              ),
                            ]
                          : null,
                    ),
                    child: Center(
                      child: Text(
                        option.label,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: 13,
                          fontWeight: selected == option.value
                              ? FontWeight.w600
                              : FontWeight.w500,
                          color: selected == option.value
                              ? scheme.onSurface
                              : scheme.onSurfaceVariant,
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

/// Sign-in screen over the platform IAM controller.
class ImLoginScreen extends StatefulWidget {
  const ImLoginScreen({
    super.key,
    required this.copy,
    required this.controller,
    required this.authState,
    required this.config,
    required this.onOpenRegister,
    required this.onOpenForgotPassword,
  });

  final ImAuthCopy copy;
  final IamFlutterMobileAuthController controller;
  final IamFlutterMobileAuthState authState;
  final IamFlutterMobileAuthRuntimeConfig config;
  final VoidCallback onOpenRegister;
  final VoidCallback onOpenForgotPassword;

  @override
  State<ImLoginScreen> createState() => _ImLoginScreenState();
}

class _ImLoginScreenState extends State<ImLoginScreen> {
  final _account = TextEditingController();
  final _password = TextEditingController();
  final _code = TextEditingController();
  bool _obscurePassword = true;
  bool _codeMode = false;
  bool _touched = false;
  String? _localError;
  String _accountType = 'personal';
  Timer? _cooldownTimer;
  int _cooldown = 0;

  IamFlutterMobileAuthRuntimeConfig get _config => widget.config;

  bool get _passwordEnabled => _config.passwordLoginEnabled;
  bool get _codeEnabled => _config.codeLoginEnabled;
  bool get _useCodeMode => _codeEnabled && (!_passwordEnabled || _codeMode);

  List<String> get _accountTypes => _config.loginAccountTypes;

  String get _effectiveAccountType =>
      _accountTypes.contains(_accountType)
          ? _accountType
          : (_accountTypes.isEmpty ? 'personal' : _accountTypes.first);

  String? get _requestAccountType =>
      (_config.hasLoginAccountScopePolicy && _accountTypes.isNotEmpty)
          ? _effectiveAccountType
          : null;

  @override
  void initState() {
    super.initState();
    _codeMode = !_passwordEnabled && _codeEnabled;
  }

  @override
  void dispose() {
    _cooldownTimer?.cancel();
    _account.dispose();
    _password.dispose();
    _code.dispose();
    super.dispose();
  }

  void _startCooldown() {
    _cooldownTimer?.cancel();
    setState(() => _cooldown = 60);
    _cooldownTimer = Timer.periodic(const Duration(seconds: 1), (timer) {
      if (!mounted) {
        timer.cancel();
        return;
      }
      setState(() {
        _cooldown = _cooldown > 0 ? _cooldown - 1 : 0;
      });
      if (_cooldown == 0) timer.cancel();
    });
  }

  Future<void> _sendCode() async {
    final account = _account.text.trim();
    if (account.isEmpty) {
      setState(() {
        _touched = true;
        _localError = widget.copy.accountRequired;
      });
      return;
    }
    if (!_config.codeLoginEnabledFor(account)) {
      setState(() {
        _touched = true;
        _localError = widget.copy.codeUnavailable;
      });
      return;
    }
    setState(() {
      _touched = true;
      _localError = null;
    });
    final ok = await widget.controller.requestVerificationCode(
      account: account,
      scene: IamFlutterMobileVerificationScene.login,
    );
    if (!mounted) return;
    if (ok) _startCooldown();
  }

  Future<void> _submit() async {
    final copy = widget.copy;
    final account = _account.text.trim();
    if (account.isEmpty) {
      setState(() {
        _touched = true;
        _localError = copy.accountRequired;
      });
      return;
    }
    if (_useCodeMode) {
      if (_code.text.trim().isEmpty) {
        setState(() {
          _touched = true;
          _localError = copy.codeRequired;
        });
        return;
      }
    } else if (_password.text.isEmpty) {
      setState(() {
        _touched = true;
        _localError = copy.passwordRequired;
      });
      return;
    }
    setState(() {
      _touched = true;
      _localError = null;
    });
    if (_useCodeMode) {
      await widget.controller.signInWithCode(
        account: account,
        code: _code.text.trim(),
        accountType: _requestAccountType,
      );
    } else {
      await widget.controller.signIn(
        username: account,
        password: _password.text,
        accountType: _requestAccountType,
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final copy = widget.copy;
    final state = widget.authState;
    final error = _localError ??
        (_touched ? state.errorMessage : null);
    final showForgot = _config.recoveryEnabled;
    final showRegister = _config.registerEnabled;
    final showModes = _passwordEnabled && _codeEnabled;
    final accountTypes = _accountTypes;

    if (_config.loginUnavailable) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(copy.signInTitle, style: Theme.of(context).textTheme.headlineSmall?.copyWith(fontWeight: FontWeight.w700)),
          const SizedBox(height: 8),
          Text(copy.signInSubtitle, style: Theme.of(context).textTheme.bodyMedium?.copyWith(color: Theme.of(context).colorScheme.onSurfaceVariant)),
          const SizedBox(height: 18),
          ImAuthErrorBanner(message: copy.codeUnavailable),
        ],
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          copy.signInTitle,
          style: Theme.of(context).textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
                letterSpacing: -0.2,
              ),
        ),
        const SizedBox(height: 6),
        Text(
          copy.signInSubtitle,
          style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
                height: 1.4,
              ),
        ),
        const SizedBox(height: 20),
        if (showModes) ...[
          _SegmentedControl(
            options: [
              _Choice('password', copy.passwordMode),
              _Choice('code', copy.codeMode),
            ],
            selected: _useCodeMode ? 'code' : 'password',
            onChanged: (value) {
              setState(() {
                _codeMode = value == 'code';
                _localError = null;
                _touched = false;
              });
            },
          ),
          const SizedBox(height: 16),
        ],
        if (accountTypes.length > 1 &&
            _config.hasLoginAccountScopePolicy) ...[
          _SegmentedControl(
            options: [
              for (final type in accountTypes)
                _Choice(
                  type,
                  type == 'enterprise' ? copy.enterprise : copy.personal,
                ),
            ],
            selected: _effectiveAccountType,
            onChanged: (value) {
              setState(() {
                _accountType = value;
                _localError = null;
                _touched = false;
              });
            },
          ),
          const SizedBox(height: 16),
        ],
        TextField(
          key: const ValueKey('im-login-account'),
          controller: _account,
          autocorrect: false,
          enableSuggestions: false,
          autofillHints: const [
            AutofillHints.username,
            AutofillHints.email,
            AutofillHints.telephoneNumber,
          ],
          keyboardType: TextInputType.text,
          textInputAction: TextInputAction.next,
          decoration: imAuthInputDecoration(
            context,
            label: _useCodeMode ? copy.accountShortLabel : copy.accountLabel,
            prefixIcon: Icons.alternate_email_rounded,
          ),
          onChanged: (_) {
            if (_localError != null) setState(() => _localError = null);
          },
        ),
        const SizedBox(height: 14),
        if (_useCodeMode) ...[
          TextField(
            key: const ValueKey('im-login-code'),
            controller: _code,
            keyboardType: TextInputType.number,
            textInputAction: TextInputAction.done,
            onSubmitted: (_) => _submit(),
            decoration: imAuthInputDecoration(
              context,
              label: copy.codeLabel,
              prefixIcon: Icons.pin_rounded,
              suffixIcon: Padding(
                padding: const EdgeInsets.only(right: 6),
                child: TextButton(
                  onPressed: state.sendingCode || _cooldown > 0
                      ? null
                      : _sendCode,
                  child: state.sendingCode
                      ? const SizedBox(
                          width: 16,
                          height: 16,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        )
                      : Text(
                          _cooldown > 0
                              ? copy.resendIn(_cooldown)
                              : copy.sendCode,
                          style: const TextStyle(fontSize: 13),
                        ),
                ),
              ),
            ),
            onChanged: (_) {
              if (_localError != null) setState(() => _localError = null);
            },
          ),
        ] else ...[
          TextField(
            key: const ValueKey('im-login-password'),
            controller: _password,
            obscureText: _obscurePassword,
            autocorrect: false,
            enableSuggestions: false,
            autofillHints: const [AutofillHints.password],
            textInputAction: TextInputAction.done,
            onSubmitted: (_) => _submit(),
            decoration: imAuthInputDecoration(
              context,
              label: copy.passwordLabel,
              prefixIcon: Icons.lock_outline_rounded,
              suffixIcon: IconButton(
                tooltip: _obscurePassword ? copy.showPassword : copy.hidePassword,
                onPressed: () =>
                    setState(() => _obscurePassword = !_obscurePassword),
                icon: Icon(
                  _obscurePassword
                      ? Icons.visibility_outlined
                      : Icons.visibility_off_outlined,
                  size: 20,
                ),
              ),
            ),
            onChanged: (_) {
              if (_localError != null) setState(() => _localError = null);
            },
          ),
        ],
        if (_touched &&
            state.notice == 'code-sent' &&
            state.errorMessage == null &&
            _localError == null) ...[
          const SizedBox(height: 12),
          _SuccessBanner(message: copy.codeSent),
        ],
        if (error != null) ...[
          const SizedBox(height: 14),
          ImAuthErrorBanner(message: error),
        ],
        const SizedBox(height: 22),
        FilledButton(
          key: const ValueKey('im-login-submit'),
          style: imAuthPrimaryButtonStyle(context),
          onPressed: state.submitting ? null : _submit,
          child: state.submitting
              ? const SizedBox(
                  width: 20,
                  height: 20,
                  child: CircularProgressIndicator(strokeWidth: 2.2),
                )
              : Text(copy.signInAction),
        ),
        const SizedBox(height: 10),
        if (showForgot)
          Align(
            alignment: Alignment.centerRight,
            child: TextButton(
              onPressed: state.submitting ? null : widget.onOpenForgotPassword,
              child: Text(
                copy.forgotPassword,
                style: const TextStyle(fontSize: 13),
              ),
            ),
          ),
        if (showRegister) ...[
          const SizedBox(height: 8),
          Wrap(
            alignment: WrapAlignment.center,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Text(
                copy.noAccount,
                style: TextStyle(
                  fontSize: 13,
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                ),
              ),
              TextButton(
                key: const ValueKey('im-open-register'),
                onPressed: state.submitting ? null : widget.onOpenRegister,
                child: Text(copy.createAccount),
              ),
            ],
          ),
        ],
      ],
    );
  }
}

class _SuccessBanner extends StatelessWidget {
  const _SuccessBanner({required this.message});

  final String message;

  @override
  Widget build(BuildContext context) {
    final color = Theme.of(context).brightness == Brightness.dark
        ? const Color(0xFF62E3B6)
        : const Color(0xFF13795B);
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 11),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: color.withValues(alpha: 0.25)),
      ),
      child: Row(
        children: [
          Icon(Icons.check_circle_outline_rounded, size: 18, color: color),
          const SizedBox(width: 10),
          Expanded(
            child: Text(
              message,
              style: TextStyle(color: color, fontSize: 13),
            ),
          ),
        ],
      ),
    );
  }
}

/// Registration screen.
class ImRegisterScreen extends StatefulWidget {
  const ImRegisterScreen({
    super.key,
    required this.copy,
    required this.controller,
    required this.authState,
    required this.config,
    required this.onBackToLogin,
  });

  final ImAuthCopy copy;
  final IamFlutterMobileAuthController controller;
  final IamFlutterMobileAuthState authState;
  final IamFlutterMobileAuthRuntimeConfig config;
  final VoidCallback onBackToLogin;

  @override
  State<ImRegisterScreen> createState() => _ImRegisterScreenState();
}

class _ImRegisterScreenState extends State<ImRegisterScreen> {
  final _account = TextEditingController();
  final _organizationName = TextEditingController();
  final _code = TextEditingController();
  final _password = TextEditingController();
  final _confirmPassword = TextEditingController();
  bool _obscurePassword = true;
  bool _obscureConfirm = true;
  bool _touched = false;
  String? _localError;
  String _accountType = 'personal';
  Timer? _cooldownTimer;
  int _cooldown = 0;

  IamFlutterMobileAuthRuntimeConfig get _config => widget.config;

  List<String> get _accountTypes => _config.registerAccountTypes;

  String get _effectiveAccountType =>
      _accountTypes.contains(_accountType)
          ? _accountType
          : (_accountTypes.isEmpty ? 'personal' : _accountTypes.first);

  String get _accountText => _account.text.trim();

  String? get _channel =>
      _accountText.isEmpty ? null : _config.registerMethod(_accountText);

  bool get _verificationRequired =>
      _accountText.isNotEmpty && _config.registerVerificationRequired(_accountText);

  @override
  void dispose() {
    _cooldownTimer?.cancel();
    _account.dispose();
    _organizationName.dispose();
    _code.dispose();
    _password.dispose();
    _confirmPassword.dispose();
    super.dispose();
  }

  void _startCooldown() {
    _cooldownTimer?.cancel();
    setState(() => _cooldown = 60);
    _cooldownTimer = Timer.periodic(const Duration(seconds: 1), (timer) {
      if (!mounted) {
        timer.cancel();
        return;
      }
      setState(() => _cooldown = _cooldown > 0 ? _cooldown - 1 : 0);
      if (_cooldown == 0) timer.cancel();
    });
  }

  Future<void> _sendCode() async {
    final account = _accountText;
    if (account.isEmpty) {
      setState(() {
        _touched = true;
        _localError = widget.copy.accountRequired;
      });
      return;
    }
    setState(() {
      _touched = true;
      _localError = null;
    });
    final ok = await widget.controller.requestVerificationCode(
      account: account,
      scene: IamFlutterMobileVerificationScene.register,
    );
    if (!mounted) return;
    if (ok) _startCooldown();
  }

  Future<void> _submit() async {
    final copy = widget.copy;
    final channel = _channel;
    if (_accountText.isEmpty) {
      setState(() {
        _touched = true;
        _localError = copy.accountRequired;
      });
      return;
    }
    if (channel == null) {
      setState(() {
        _touched = true;
        _localError = copy.registerChannelUnavailable;
      });
      return;
    }
    if (_effectiveAccountType == 'enterprise' &&
        _organizationName.text.trim().isEmpty) {
      setState(() {
        _touched = true;
        _localError = copy.organizationNameRequired;
      });
      return;
    }
    if (_password.text.length < iamFlutterMobileAuthMinPasswordLength) {
      setState(() {
        _touched = true;
        _localError = copy.passwordTooShort;
      });
      return;
    }
    if (_password.text != _confirmPassword.text) {
      setState(() {
        _touched = true;
        _localError = copy.confirmMismatch;
      });
      return;
    }
    if (_verificationRequired && _code.text.trim().isEmpty) {
      setState(() {
        _touched = true;
        _localError = copy.codeRequired;
      });
      return;
    }
    setState(() {
      _touched = true;
      _localError = null;
    });
    final draft = IamFlutterMobileRegisterDraft(
      account: _accountText,
      accountType: _effectiveAccountType,
      channel: channel,
      code: _code.text.trim(),
      confirmPassword: _confirmPassword.text,
      organizationName: _organizationName.text.trim(),
      password: _password.text,
    );
    await widget.controller.register(
      draft,
      verificationRequired: _verificationRequired,
    );
  }

  @override
  Widget build(BuildContext context) {
    final copy = widget.copy;
    final state = widget.authState;
    final error = _localError ?? (_touched ? state.errorMessage : null);
    final accountTypes = _accountTypes;
    if (accountTypes.isEmpty || !_config.registerEnabled) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(copy.registerTitle, style: Theme.of(context).textTheme.headlineSmall?.copyWith(fontWeight: FontWeight.w700)),
          const SizedBox(height: 8),
          Text(copy.registerUnavailable, style: Theme.of(context).textTheme.bodyMedium),
          const SizedBox(height: 18),
          OutlinedButton(
            onPressed: widget.onBackToLogin,
            child: Text(copy.backToSignIn),
          ),
        ],
      );
    }
    final showCode = _verificationRequired;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          copy.registerTitle,
          style: Theme.of(context).textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
                letterSpacing: -0.2,
              ),
        ),
        const SizedBox(height: 6),
        Text(
          copy.registerSubtitle,
          style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
                height: 1.4,
              ),
        ),
        const SizedBox(height: 18),
        if (accountTypes.length > 1) ...[
          _SegmentedControl(
            options: [
              for (final type in accountTypes)
                _Choice(
                  type,
                  type == 'enterprise' ? copy.enterprise : copy.personal,
                ),
            ],
            selected: _effectiveAccountType,
            onChanged: (value) {
              setState(() {
                _accountType = value;
                _localError = null;
                _touched = false;
              });
            },
          ),
          const SizedBox(height: 16),
        ],
        if (_effectiveAccountType == 'enterprise') ...[
          TextField(
            key: const ValueKey('im-register-org'),
            controller: _organizationName,
            textInputAction: TextInputAction.next,
            decoration: imAuthInputDecoration(
              context,
              label: copy.orgNameLabel,
              prefixIcon: Icons.business_rounded,
            ),
            onChanged: (_) {
              if (_localError != null) setState(() => _localError = null);
            },
          ),
          const SizedBox(height: 14),
        ],
        TextField(
          key: const ValueKey('im-register-account'),
          controller: _account,
          autocorrect: false,
          enableSuggestions: false,
          textInputAction: TextInputAction.next,
          decoration: imAuthInputDecoration(
            context,
            label: copy.accountLabel,
            prefixIcon: Icons.alternate_email_rounded,
          ),
          onChanged: (_) => setState(() {
            _localError = null;
          }),
        ),
        const SizedBox(height: 14),
        if (showCode) ...[
          TextField(
            key: const ValueKey('im-register-code'),
            controller: _code,
            keyboardType: TextInputType.number,
            textInputAction: TextInputAction.next,
            decoration: imAuthInputDecoration(
              context,
              label: copy.codeLabel,
              prefixIcon: Icons.pin_rounded,
              suffixIcon: Padding(
                padding: const EdgeInsets.only(right: 6),
                child: TextButton(
                  onPressed: state.sendingCode || _cooldown > 0
                      ? null
                      : _sendCode,
                  child: state.sendingCode
                      ? const SizedBox(
                          width: 16,
                          height: 16,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        )
                      : Text(
                          _cooldown > 0
                              ? copy.resendIn(_cooldown)
                              : copy.sendCode,
                          style: const TextStyle(fontSize: 13),
                        ),
                ),
              ),
            ),
          ),
          const SizedBox(height: 14),
        ],
        TextField(
          key: const ValueKey('im-register-password'),
          controller: _password,
          obscureText: _obscurePassword,
          autocorrect: false,
          enableSuggestions: false,
          textInputAction: TextInputAction.next,
          decoration: imAuthInputDecoration(
            context,
            label: copy.passwordLabel,
            prefixIcon: Icons.lock_outline_rounded,
            suffixIcon: IconButton(
              tooltip: _obscurePassword ? copy.showPassword : copy.hidePassword,
              onPressed: () =>
                  setState(() => _obscurePassword = !_obscurePassword),
              icon: Icon(
                _obscurePassword
                    ? Icons.visibility_outlined
                    : Icons.visibility_off_outlined,
                size: 20,
              ),
            ),
          ),
          onChanged: (_) {
            if (_localError != null) setState(() => _localError = null);
          },
        ),
        const SizedBox(height: 14),
        TextField(
          key: const ValueKey('im-register-confirm'),
          controller: _confirmPassword,
          obscureText: _obscureConfirm,
          autocorrect: false,
          enableSuggestions: false,
          textInputAction: TextInputAction.done,
          onSubmitted: (_) => _submit(),
          decoration: imAuthInputDecoration(
            context,
            label: copy.confirmPasswordLabel,
            prefixIcon: Icons.lock_reset_rounded,
            suffixIcon: IconButton(
              tooltip: _obscureConfirm ? copy.showPassword : copy.hidePassword,
              onPressed: () => setState(() => _obscureConfirm = !_obscureConfirm),
              icon: Icon(
                _obscureConfirm
                    ? Icons.visibility_outlined
                    : Icons.visibility_off_outlined,
                size: 20,
              ),
            ),
          ),
          onChanged: (_) {
            if (_localError != null) setState(() => _localError = null);
          },
        ),
        if (_touched &&
            state.notice == 'code-sent' &&
            state.errorMessage == null &&
            _localError == null) ...[
          const SizedBox(height: 12),
          _SuccessBanner(message: copy.codeSent),
        ],
        if (error != null) ...[
          const SizedBox(height: 14),
          ImAuthErrorBanner(message: error),
        ],
        const SizedBox(height: 22),
        FilledButton(
          key: const ValueKey('im-register-submit'),
          style: imAuthPrimaryButtonStyle(context),
          onPressed: state.submitting ? null : _submit,
          child: state.submitting
              ? const SizedBox(
                  width: 20,
                  height: 20,
                  child: CircularProgressIndicator(strokeWidth: 2.2),
                )
              : Text(copy.registerAction),
        ),
        const SizedBox(height: 10),
        Wrap(
          alignment: WrapAlignment.center,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Text(
              copy.haveAccount,
              style: TextStyle(
                fontSize: 13,
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
            ),
            TextButton(
              onPressed: state.submitting ? null : widget.onBackToLogin,
              child: Text(copy.backToSignIn),
            ),
          ],
        ),
      ],
    );
  }
}

/// Password reset screen.
class ImForgotPasswordScreen extends StatefulWidget {
  const ImForgotPasswordScreen({
    super.key,
    required this.copy,
    required this.controller,
    required this.authState,
    required this.onReset,
    required this.onBackToLogin,
  });

  final ImAuthCopy copy;
  final IamFlutterMobileAuthController controller;
  final IamFlutterMobileAuthState authState;
  final VoidCallback onReset;
  final VoidCallback onBackToLogin;

  @override
  State<ImForgotPasswordScreen> createState() => _ImForgotPasswordScreenState();
}

class _ImForgotPasswordScreenState extends State<ImForgotPasswordScreen> {
  final _account = TextEditingController();
  final _code = TextEditingController();
  final _newPassword = TextEditingController();
  final _confirmPassword = TextEditingController();
  bool _obscureNew = true;
  bool _obscureConfirm = true;
  bool _touched = false;
  String? _localError;
  Timer? _cooldownTimer;
  int _cooldown = 0;

  @override
  void dispose() {
    _cooldownTimer?.cancel();
    _account.dispose();
    _code.dispose();
    _newPassword.dispose();
    _confirmPassword.dispose();
    super.dispose();
  }

  void _startCooldown() {
    _cooldownTimer?.cancel();
    setState(() => _cooldown = 60);
    _cooldownTimer = Timer.periodic(const Duration(seconds: 1), (timer) {
      if (!mounted) {
        timer.cancel();
        return;
      }
      setState(() => _cooldown = _cooldown > 0 ? _cooldown - 1 : 0);
      if (_cooldown == 0) timer.cancel();
    });
  }

  Future<void> _sendCode() async {
    final account = _account.text.trim();
    if (account.isEmpty) {
      setState(() {
        _touched = true;
        _localError = widget.copy.accountRequired;
      });
      return;
    }
    setState(() {
      _touched = true;
      _localError = null;
    });
    final ok = await widget.controller.requestResetCode(account);
    if (!mounted) return;
    if (ok) _startCooldown();
  }

  Future<void> _submit() async {
    final copy = widget.copy;
    if (_account.text.trim().isEmpty) {
      setState(() {
        _touched = true;
        _localError = copy.accountRequired;
      });
      return;
    }
    if (_code.text.trim().isEmpty) {
      setState(() {
        _touched = true;
        _localError = copy.codeRequired;
      });
      return;
    }
    if (_newPassword.text.length < iamFlutterMobileAuthMinPasswordLength) {
      setState(() {
        _touched = true;
        _localError = copy.passwordTooShort;
      });
      return;
    }
    if (_newPassword.text != _confirmPassword.text) {
      setState(() {
        _touched = true;
        _localError = copy.confirmMismatch;
      });
      return;
    }
    setState(() {
      _touched = true;
      _localError = null;
    });
    final ok = await widget.controller.resetPassword(
      IamFlutterMobileAuthResetDraft(
        account: _account.text.trim(),
        code: _code.text.trim(),
        newPassword: _newPassword.text,
        confirmPassword: _confirmPassword.text,
      ),
    );
    if (!mounted || !ok) return;
    _code.clear();
    _newPassword.clear();
    _confirmPassword.clear();
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(copy.passwordUpdated)),
    );
    widget.onReset();
  }

  @override
  Widget build(BuildContext context) {
    final copy = widget.copy;
    final state = widget.authState;
    final error = _localError ?? (_touched ? state.errorMessage : null);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          copy.forgotTitle,
          style: Theme.of(context).textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
                letterSpacing: -0.2,
              ),
        ),
        const SizedBox(height: 6),
        Text(
          copy.forgotSubtitle,
          style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
                height: 1.4,
              ),
        ),
        const SizedBox(height: 18),
        TextField(
          key: const ValueKey('im-forgot-account'),
          controller: _account,
          autocorrect: false,
          enableSuggestions: false,
          textInputAction: TextInputAction.next,
          decoration: imAuthInputDecoration(
            context,
            label: copy.accountLabel,
            prefixIcon: Icons.alternate_email_rounded,
          ),
          onChanged: (_) {
            if (_localError != null) setState(() => _localError = null);
          },
        ),
        const SizedBox(height: 14),
        TextField(
          key: const ValueKey('im-forgot-code'),
          controller: _code,
          keyboardType: TextInputType.number,
          textInputAction: TextInputAction.next,
          decoration: imAuthInputDecoration(
            context,
            label: copy.codeLabel,
            prefixIcon: Icons.pin_rounded,
            suffixIcon: Padding(
              padding: const EdgeInsets.only(right: 6),
              child: TextButton(
                onPressed: state.sendingCode || _cooldown > 0
                    ? null
                    : _sendCode,
                child: state.sendingCode
                    ? const SizedBox(
                        width: 16,
                        height: 16,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : Text(
                        _cooldown > 0
                            ? copy.resendIn(_cooldown)
                            : copy.sendCode,
                        style: const TextStyle(fontSize: 13),
                      ),
              ),
            ),
          ),
        ),
        const SizedBox(height: 14),
        TextField(
          key: const ValueKey('im-forgot-new-password'),
          controller: _newPassword,
          obscureText: _obscureNew,
          autocorrect: false,
          enableSuggestions: false,
          textInputAction: TextInputAction.next,
          decoration: imAuthInputDecoration(
            context,
            label: copy.newPasswordLabel,
            prefixIcon: Icons.lock_outline_rounded,
            suffixIcon: IconButton(
              tooltip: _obscureNew ? copy.showPassword : copy.hidePassword,
              onPressed: () => setState(() => _obscureNew = !_obscureNew),
              icon: Icon(
                _obscureNew
                    ? Icons.visibility_outlined
                    : Icons.visibility_off_outlined,
                size: 20,
              ),
            ),
          ),
          onChanged: (_) {
            if (_localError != null) setState(() => _localError = null);
          },
        ),
        const SizedBox(height: 14),
        TextField(
          key: const ValueKey('im-forgot-confirm'),
          controller: _confirmPassword,
          obscureText: _obscureConfirm,
          autocorrect: false,
          enableSuggestions: false,
          textInputAction: TextInputAction.done,
          onSubmitted: (_) => _submit(),
          decoration: imAuthInputDecoration(
            context,
            label: copy.repeatNewPasswordLabel,
            prefixIcon: Icons.lock_reset_rounded,
            suffixIcon: IconButton(
              tooltip: _obscureConfirm ? copy.showPassword : copy.hidePassword,
              onPressed: () =>
                  setState(() => _obscureConfirm = !_obscureConfirm),
              icon: Icon(
                _obscureConfirm
                    ? Icons.visibility_outlined
                    : Icons.visibility_off_outlined,
                size: 20,
              ),
            ),
          ),
        ),
        if (_touched &&
            state.notice == 'code-sent' &&
            state.errorMessage == null &&
            _localError == null) ...[
          const SizedBox(height: 12),
          _SuccessBanner(message: copy.codeSent),
        ],
        if (error != null) ...[
          const SizedBox(height: 14),
          ImAuthErrorBanner(message: error),
        ],
        const SizedBox(height: 22),
        FilledButton(
          key: const ValueKey('im-forgot-submit'),
          style: imAuthPrimaryButtonStyle(context),
          onPressed: state.sendingCode || state.resetting ? null : _submit,
          child: state.sendingCode
              ? const SizedBox(
                  width: 20,
                  height: 20,
                  child: CircularProgressIndicator(strokeWidth: 2.2),
                )
              : Text(copy.setNewPasswordAction),
        ),
        const SizedBox(height: 10),
        TextButton(
          onPressed: state.sendingCode ? null : widget.onBackToLogin,
          child: Text(copy.backToSignIn),
        ),
      ],
    );
  }
}

/// Explicit personal/organization choice for a pending login context.
class ImContextSelectionScreen extends StatelessWidget {
  const ImContextSelectionScreen({
    super.key,
    required this.copy,
    required this.controller,
    required this.authState,
    required this.onBack,
  });

  final ImAuthCopy copy;
  final IamFlutterMobileAuthController controller;
  final IamFlutterMobileAuthState authState;
  final VoidCallback onBack;

  @override
  Widget build(BuildContext context) {
    final challenge = authState.challenge;
    final error = authState.errorMessage;
    final scheme = Theme.of(context).colorScheme;
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          copy.contextTitle,
          style: Theme.of(context).textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
                letterSpacing: -0.2,
              ),
        ),
        const SizedBox(height: 6),
        Text(
          copy.contextSubtitle,
          style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                color: scheme.onSurfaceVariant,
                height: 1.4,
              ),
        ),
        const SizedBox(height: 18),
        if (challenge == null)
          ImAuthErrorBanner(message: copy.contextExpired)
        else ...[
          if (challenge.challengeType == 'LOGIN_CONTEXT_SELECTION') ...[
            _ContextOptionTile(
              key: const ValueKey('context-personal'),
              icon: Icons.person_rounded,
              title: challenge.personalDisplayName ?? copy.personalAccount,
              subtitle: copy.personal,
              enabled: !authState.submitting,
              onTap: () => controller.selectPersonalContext(),
            ),
            const SizedBox(height: 10),
          ],
          for (final choice in challenge.organizations) ...[
            _ContextOptionTile(
              key: ValueKey('context-${choice.organizationId}'),
              icon: Icons.apartment_rounded,
              title: choice.displayName ?? choice.name ?? choice.organizationId,
              subtitle: [
                choice.membershipKind,
                if (choice.verificationStatus == 'verified') copy.certified,
              ].whereType<String>().where((v) => v.isNotEmpty).join(' · '),
              enabled: !authState.submitting,
              badge: choice.verificationStatus == 'verified',
              onTap: () =>
                  controller.selectOrganizationContext(choice.organizationId),
            ),
            const SizedBox(height: 10),
          ],
        ],
        if (error != null && challenge != null) ...[
          const SizedBox(height: 4),
          ImAuthErrorBanner(message: error),
        ],
        const SizedBox(height: 10),
        OutlinedButton(
          key: const ValueKey('im-context-back'),
          style: OutlinedButton.styleFrom(
            minimumSize: const Size.fromHeight(48),
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(14),
            ),
          ),
          onPressed: authState.submitting ? null : onBack,
          child: Text(copy.back),
        ),
        if (dark) const SizedBox(height: 0),
      ],
    );
  }
}

class _ContextOptionTile extends StatelessWidget {
  const _ContextOptionTile({
    super.key,
    required this.icon,
    required this.title,
    required this.subtitle,
    required this.enabled,
    required this.onTap,
    this.badge = false,
  });

  final IconData icon;
  final String title;
  final String subtitle;
  final bool enabled;
  final VoidCallback onTap;
  final bool badge;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Material(
      color: dark
          ? Colors.white.withValues(alpha: 0.04)
          : const Color(0xFFF4F7FB),
      borderRadius: BorderRadius.circular(16),
      child: InkWell(
        borderRadius: BorderRadius.circular(16),
        onTap: enabled ? onTap : null,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 14),
          child: Row(
            children: [
              Container(
                width: 40,
                height: 40,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: scheme.primary.withValues(alpha: 0.12),
                ),
                child: Icon(icon, size: 20, color: scheme.primary),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Flexible(
                          child: Text(
                            title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: const TextStyle(
                              fontSize: 15,
                              fontWeight: FontWeight.w600,
                            ),
                          ),
                        ),
                        if (badge) ...[
                          const SizedBox(width: 6),
                          Container(
                            padding: const EdgeInsets.symmetric(
                              horizontal: 7,
                              vertical: 2,
                            ),
                            decoration: BoxDecoration(
                              color: const Color(0xFF13795B)
                                  .withValues(alpha: 0.14),
                              borderRadius: BorderRadius.circular(999),
                            ),
                            child: Text(
                              subtitle.isEmpty ? '' : '✓',
                              style: const TextStyle(
                                fontSize: 10,
                                color: Color(0xFF13795B),
                                fontWeight: FontWeight.w700,
                              ),
                            ),
                          ),
                        ],
                      ],
                    ),
                    if (subtitle.isNotEmpty) ...[
                      const SizedBox(height: 2),
                      Text(
                        subtitle,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: 12,
                          color: scheme.onSurfaceVariant,
                        ),
                      ),
                    ],
                  ],
                ),
              ),
              Icon(
                Icons.arrow_forward_ios_rounded,
                size: 14,
                color: scheme.onSurfaceVariant,
              ),
            ],
          ),
        ),
      ),
    );
  }
}
