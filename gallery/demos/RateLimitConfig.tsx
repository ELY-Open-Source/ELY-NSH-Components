import { View } from "nsh";
import { RateLimitConfig } from "ely/ai";

/** 2625 RateLimitConfig: rate limits for a key: requests a minute, tokens a minute and requests at once, and a key to save them. */
export function Demo() {
  return (
    <View class="gap-6">
      <RateLimitConfig requests={600} tokens={200000} concurrent={8} />
      <RateLimitConfig requests={60} tokens={40000} concurrent={2} variant="spin" />
    </View>
  );
}
