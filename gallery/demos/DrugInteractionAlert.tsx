import { View } from "nsh";
import { DrugInteractionAlert } from "ely/medical";
import { sample } from "../samples/medical";

/** 0900 DrugInteractionAlert: two medicines that interact: the warning at its severity, how they interact, what it does and how to manage it, a reason picked to go ahead anyway, and keys to change the order or override. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrugInteractionAlert title={sample.interaction_title} body={sample.interaction_body} details={sample.interaction_details} severity={2} />
      <DrugInteractionAlert title={sample.interaction_title} body={sample.interaction_body} details={sample.interaction_details} severity={1} variant="card" />
    </View>
  );
}
