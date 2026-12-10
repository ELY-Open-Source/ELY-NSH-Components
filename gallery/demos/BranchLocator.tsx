import { View } from "nsh";
import { BranchLocator } from "ely/banking";
import { sample } from "../samples/banking";

/** 0585 BranchLocator: finding a branch: searched by name or area, filtered by service, listed with distance, the picked one's address and hours shown with directions. */
export function Demo() {
  return (
    <View class="gap-6">
      <BranchLocator names={sample.branches} distances={sample.branch_distances} services={sample.branch_services} details={sample.branch_details} />
      <BranchLocator names={sample.branches} distances={sample.branch_distances} services={sample.branch_services} details={sample.branch_details} variant="index" />
    </View>
  );
}
