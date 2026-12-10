import { View } from "nsh";
import { SubscribeButton } from "ely/media";

/** 1979 SubscribeButton: subscribing to a channel: a key that fills once subscribed, and beside it a bell list for how often to hear of new videos. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubscribeButton />
      <SubscribeButton subscribed={true} bell={1} variant="accent" size="large" />
    </View>
  );
}
