import { View } from "nsh";
import { OpenDataPortal } from "ely/gov";
import { sample } from "../samples/gov";

/** 2523 OpenDataPortal: the open data portal: the portal's headline figures, and a search across datasets by category with each dataset's format and update. */
export function Demo() {
  return (
    <View class="gap-6">
      <OpenDataPortal figures={["1 284", "52 310", "Today"]} categories={sample.data_categories} datasets={sample.datasets} details={sample.dataset_details} />
      <OpenDataPortal figures={["1 284", "52 310", "Today"]} categories={sample.data_categories} datasets={sample.datasets} details={sample.dataset_details} variant="list" />
    </View>
  );
}
