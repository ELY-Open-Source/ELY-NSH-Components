import { View } from "nsh";
import { CloseButton } from "ely-nsh";

export default function CloseButtons() {
  return (
    <View class="flex-row items-center gap-4">
      <CloseButton label="Close panel" size="small" />
      <CloseButton label="Close panel" />
      <CloseButton label="Close panel" size="large" />
    </View>
  );
}
