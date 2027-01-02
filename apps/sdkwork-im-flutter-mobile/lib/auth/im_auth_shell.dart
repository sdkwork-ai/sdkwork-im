import 'package:flutter/material.dart';
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';

/// IM branding injected into the reusable SDKWork IAM minimal auth components.
const IamAuthMinimalBranding imAuthMinimalBranding = IamAuthMinimalBranding(
  appName: 'SDKWork IM',
  logoIcon: Icons.forum_rounded,
  accentColor: Color(0xFF2563EB),
);

/// Small top strip used on the signed-in surface.
class ImSignedInStrip extends StatelessWidget {
  const ImSignedInStrip({
    super.key,
    required this.userId,
    required this.tenantId,
    required this.organizationId,
    required this.onSignOut,
  });

  final String userId;
  final String tenantId;
  final String organizationId;
  final Future<void> Function() onSignOut;

  @override
  Widget build(BuildContext context) {
    final zh = Localizations.localeOf(context).languageCode == 'zh';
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
                child:
                    Icon(Icons.person_rounded, size: 18, color: scheme.primary),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      '${zh ? '当前登录' : 'Signed in as'} $userId',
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
                label: Text(zh ? '退出登录' : 'Sign out'),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
