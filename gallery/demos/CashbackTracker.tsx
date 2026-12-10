import { View } from "nsh";
import { CashbackTracker } from "ely/banking";
import { sample } from "../samples/banking";

/** 0523 CashbackTracker: cashback earned this year on a stat card with its months traced, and where it came from as tiles by category. */
export function Demo() {
  return (
    <View class="gap-6">
      <CashbackTracker total="$184.36" change="+$12.40" monthly={[22.1, 26.4, 24.9, 31.2, 36.8, 42.9]} categories={sample.spend_categories} amounts={[61.2, 12.4, 48.9, 40.1, 21.7]} currency="USD" />
      <CashbackTracker total="$184.36" change="-$3.10" monthly={[42.9, 39.8]} categories={sample.spend_categories} amounts={[61.2, 12.4, 48.9, 40.1, 21.7]} currency="USD" variant="outline" />
    </View>
  );
}
