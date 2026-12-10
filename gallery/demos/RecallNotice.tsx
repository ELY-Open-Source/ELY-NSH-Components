import { View } from "nsh";
import { RecallNotice } from "ely/car";
import { sample } from "../samples/car";

/** 1718 RecallNotice: a safety recall on the car: what is wrong, the campaign, remedy and date, a key to book the repair and one to close the notice. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecallNotice title={sample.recall_title} body={sample.recall_body} details={sample.recall_details} />
      <RecallNotice title={sample.recall_title} body={sample.recall_body} details={sample.recall_details} variant="danger" />
    </View>
  );
}
