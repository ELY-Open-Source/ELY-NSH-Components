import { View } from "nsh";
import { Form, TextField } from "ely-nsh";

export default function FormDemo() {
  return (
    <View class="w-full max-w-[560px]">
      <Form title="Session settings" submit="Save">
        <TextField label="Session name" />
      </Form>
    </View>
  );
}
