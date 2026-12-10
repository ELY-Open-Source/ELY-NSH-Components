import { View } from "nsh";
import { QuotaUsage } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1253 QuotaUsage: an account's quotas: each quota's name, a bar of how much is used with used and limit, and a key to ask for more on those past 80 percent. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuotaUsage names={sample.quotas} used={sample.quota_used} limits={sample.quota_limits} />
      <QuotaUsage names={sample.quotas} used={sample.quota_used} limits={sample.quota_limits} variant="cells" />
    </View>
  );
}
