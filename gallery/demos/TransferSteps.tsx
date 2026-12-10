import { View } from "nsh";
import { TransferSteps } from "ely/travel";
import { sample } from "../samples/travel";

/** 1754 TransferSteps: the legs of a journey as steps to follow: walk, ride, change; the current one described, with the changes, walking and total time over them. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransferSteps steps={sample.transfer_steps} details={sample.transfer_details} current={1} figures={sample.transfer_figures} />
      <TransferSteps steps={sample.transfer_steps} details={sample.transfer_details} current={2} figures={sample.transfer_figures} variant="row" />
    </View>
  );
}
