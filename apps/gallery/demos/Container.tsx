import { View } from "nsh";
import { Container, Heading, Text as Body } from "ely-nsh";

export default function ContainerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Container>
        <Heading text="Night drive session" />
        <Body text="Four takes of the lead are tracked and ready for comping." />
      </Container>
    </View>
  );
}
