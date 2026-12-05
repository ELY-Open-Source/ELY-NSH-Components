import { View } from "nsh";
import { Grid, Text as Body } from "ely-nsh";

export default function GridDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Grid columns={4}>
        {["Kick", "Snare", "Hat", "Clap", "Tom", "Rim", "Perc", "Crash"].map((pad) => <Body text={pad} />)}
      </Grid>
    </View>
  );
}
