import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0909 MedAdherenceChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0909" } });
  await measure(app, "0909 MedAdherenceChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0909 MEDADHERENCECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
