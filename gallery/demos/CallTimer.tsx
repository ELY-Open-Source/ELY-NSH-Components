import { View } from "nsh";
import { CallTimer } from "ely/social";

/** 1922 CallTimer: how long a call has run, in segment digits beside a lamp that lights once the call connects. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallTimer seconds={75} connected={true} />
      <CallTimer seconds={3725} connected={false} variant="lcd" size="large" />
    </View>
  );
}
