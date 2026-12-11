import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2540 ArtifactPreview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2540" } });
  await measure(app, "2540 ArtifactPreview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2540 ARTIFACTPREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
