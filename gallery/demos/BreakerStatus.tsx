import { View } from "nsh";
import { BreakerStatus } from "ely/energy";
import { sample } from "../samples/energy";

/** 2301 BreakerStatus: one breaker: a lamp while it is closed, when it last operated, its ratings, and a held key to trip or close it. */
export function Demo() {
  return (
    <View class="gap-6">
      <BreakerStatus name="Q12" checked={true} operated={1765000000000} ratings={sample.breaker_ratings} />
      <BreakerStatus name="Q7" checked={false} operated={1764900000000} ratings={sample.breaker_ratings} variant="ink" />
    </View>
  );
}
