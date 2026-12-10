import { View } from "nsh";
import { ProductTourStep } from "ely/saas";
import { sample } from "../samples/saas";

/** 1058 ProductTourStep: one stop of a product tour: a bubble pointing at a control with what it does, dots for the stops, and keys to go back, on or finish. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductTourStep targets={sample.tour_targets} titles={sample.tour_titles} bodies={sample.tour_bodies} />
      <ProductTourStep targets={sample.tour_targets} titles={sample.tour_titles} bodies={sample.tour_bodies} variant="ink" />
    </View>
  );
}
