import { View } from "nsh";
import { Box, Text as Body } from "ely-nsh";

export default function BoxDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Box>
        <Body text="Route each channel to its own stem." />
      </Box>
    </View>
  );
}
