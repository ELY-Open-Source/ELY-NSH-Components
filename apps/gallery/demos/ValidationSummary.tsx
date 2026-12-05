import { View } from "nsh";
import { ValidationSummary } from "ely-nsh";

export default function ValidationSummaryDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <ValidationSummary errors={["Session name is required", "Sample rate is not valid"]} />
    </View>
  );
}
