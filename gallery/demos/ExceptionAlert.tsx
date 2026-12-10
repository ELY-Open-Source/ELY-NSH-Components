import { View } from "nsh";
import { ExceptionAlert } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0709 ExceptionAlert: a shipment gone wrong as an alert naming the kind of trouble, with the fixes to choose between and a key to apply one; dismissed, it folds away. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExceptionAlert kind={0} reason={sample.exception_reasons[0]} />
      <ExceptionAlert kind={1} reason={sample.exception_reasons[1]} variant="danger" />
    </View>
  );
}
