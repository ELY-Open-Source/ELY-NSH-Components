import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1732 FareEstimate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1732" } });
  await measure(app, "1732 FareEstimate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1732 FAREESTIMATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
