import { View } from "nsh";
import { PreApprovalBadge } from "ely/banking";

/** 0567 PreApprovalBadge: a pre-approval stamp: how much it covers in a window, a countdown to when it lapses, what it means behind a hint key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PreApprovalBadge amount="$350,000" expires={Date.now() + 2592000000} />
      <PreApprovalBadge amount="$25,000" expires={Date.now() + 604800000} variant="ink" size="large" />
    </View>
  );
}
