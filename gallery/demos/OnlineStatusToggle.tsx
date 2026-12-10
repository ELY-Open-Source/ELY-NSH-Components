import { View } from "nsh";
import { OnlineStatusToggle } from "ely/social";

/** 1954 OnlineStatusToggle: whether others see you online: a switch, who may see it, and a preview of the lamp and last-seen line they get. */
export function Demo() {
  return (
    <View class="gap-6">
      <OnlineStatusToggle checked={true} audience={1} />
      <OnlineStatusToggle checked={false} audience={0} variant="solid" />
    </View>
  );
}
