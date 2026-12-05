import { View } from "nsh";
import { LinkButton } from "ely-nsh";

export default function LinkButtons() {
  return (
    <View class="flex-row flex-wrap items-center justify-center gap-6">
      <LinkButton label="Changelog" />
      <LinkButton label="License" />
    </View>
  );
}
