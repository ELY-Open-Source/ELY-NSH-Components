import { View } from "nsh";
import { UnreadDivider } from "ely/social";

/** 1861 UnreadDivider: the line where unread messages begin: a vermilion rule with the count of new messages on it, and a key to mark them read. */
export function Demo() {
  return (
    <View class="gap-6">
      <UnreadDivider count={4} />
      <UnreadDivider count={128} variant="dotted" />
    </View>
  );
}
