import { View } from "nsh";
import { RerouteBanner } from "ely/car";

/** 1649 RerouteBanner: a banner when a faster route turns up, with the minutes it saves, a key to take it and a close key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RerouteBanner minutes={6} />
      <RerouteBanner minutes={14} variant="warning" />
    </View>
  );
}
