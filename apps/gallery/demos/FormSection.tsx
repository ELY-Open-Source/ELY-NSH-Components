import { View } from "nsh";
import { FormSection, TextField } from "ely-nsh";

export default function FormSectionDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <FormSection legend="Routing">
        <TextField label="Input" />
        <TextField label="Output" />
      </FormSection>
    </View>
  );
}
