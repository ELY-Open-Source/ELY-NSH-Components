import { View } from "nsh";
import { EncryptionBadge } from "ely/social";

/** 1941 EncryptionBadge: how a chat is protected: a lamp lit for end-to-end, the stamp saying which, and a link to read what it means. */
export function Demo() {
  return (
    <View class="gap-6">
      <EncryptionBadge kind={0} />
      <EncryptionBadge kind={1} variant="outline" size="large" />
    </View>
  );
}
