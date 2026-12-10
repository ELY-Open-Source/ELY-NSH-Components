import { View } from "nsh";
import { ProtocolBadge } from "ely/home";

/** 1606 ProtocolBadge: the protocol a device speaks as a tag, with its radio band beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProtocolBadge protocol={0} />
      <ProtocolBadge protocol={3} variant="outline" />
    </View>
  );
}
