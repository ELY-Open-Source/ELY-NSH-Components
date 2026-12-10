import { View } from "nsh";
import { CategoryBreakdown } from "ely/banking";
import { sample } from "../samples/banking";

/** 0480 CategoryBreakdown: spending by category as a donut with the total in its hole, and a table of each category's amount and share. */
export function Demo() {
  return (
    <View class="gap-6">
      <CategoryBreakdown categories={sample.spend_categories} amounts={[612.4, 1450, 220.75, 184.2, 96]} currency="USD" />
      <CategoryBreakdown categories={sample.spend_categories} amounts={[612.4, 1450, 220.75, 184.2, 96]} currency="USD" variant="pie" />
    </View>
  );
}
