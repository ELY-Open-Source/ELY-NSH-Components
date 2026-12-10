import { View } from "nsh";
import { FeatureRequestBoard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1158 FeatureRequestBoard: what customers ask the product to do: requests on a board from review to shipped, each with its votes, sorted by votes or age, and a box to post a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeatureRequestBoard titles={sample.requests} votes={sample.request_votes} lanes={sample.request_lanes} />
      <FeatureRequestBoard titles={sample.requests} votes={sample.request_votes} lanes={sample.request_lanes} variant="lanes" />
    </View>
  );
}
