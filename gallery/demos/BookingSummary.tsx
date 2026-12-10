import { View } from "nsh";
import { BookingSummary } from "ely/travel";
import { sample } from "../samples/travel";

/** 1801 BookingSummary: the whole booking before paying: each item with its parts folded under it and their prices, the total, and a pay key that spins while it pays. */
export function Demo() {
  return (
    <View class="gap-6">
      <BookingSummary rows={sample.summary_rows} depths={sample.summary_depths} total={sample.summary_total} />
      <BookingSummary rows={sample.summary_rows} depths={sample.summary_depths} total={sample.summary_total} loading variant="outline" />
    </View>
  );
}
