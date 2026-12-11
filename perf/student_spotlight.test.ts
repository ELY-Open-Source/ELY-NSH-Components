import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0967 StudentSpotlight: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0967" } });
  await measure(app, "0967 StudentSpotlight mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0967 STUDENTSPOTLIGHT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
