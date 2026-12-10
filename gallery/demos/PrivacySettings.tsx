import { View } from "nsh";
import { PrivacySettings } from "ely/social";

/** 1938 PrivacySettings: privacy by category: a rail of account, messages and profile beside switch and audience rows, with a reset. */
export function Demo() {
  return (
    <View class="gap-6">
      <PrivacySettings values={[1, 1, 0, 1, 1]} />
      <PrivacySettings values={[0, 0, 0, 2, 0]} variant="plain" />
    </View>
  );
}
