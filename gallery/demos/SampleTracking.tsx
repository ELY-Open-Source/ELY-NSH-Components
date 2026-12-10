import { View } from "nsh";
import { SampleTracking } from "ely/medical";
import { sample } from "../samples/medical";

/** 0891 SampleTracking: where a sample is: its accession, the stage from collected to resulted, and each scan on a rail with time and place. */
export function Demo() {
  return (
    <View class="gap-6">
      <SampleTracking accession="ACC-7731042" stage={2} scans={sample.sample_scans} times={sample.sample_times} places={sample.sample_places} />
      <SampleTracking accession="ACC-7731043" stage={3} scans={sample.sample_scans} times={sample.sample_times} places={sample.sample_places} variant="numbered" />
    </View>
  );
}
