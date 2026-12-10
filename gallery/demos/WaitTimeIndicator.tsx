import { View } from "nsh";
import { WaitTimeIndicator } from "ely/medical";

/** 0844 WaitTimeIndicator: how long the wait is: a meter of the expected minutes, how many are ahead, and how long ago the estimate was made. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaitTimeIndicator minutes={25} ahead={4} updated={Date.now() - 120000} />
      <WaitTimeIndicator minutes={70} ahead={11} updated={Date.now() - 600000} variant="meter" size="large" />
    </View>
  );
}
