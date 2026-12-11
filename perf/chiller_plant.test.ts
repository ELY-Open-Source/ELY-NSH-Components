import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2282 ChillerPlant: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2282" } });
  await measure(app, "2282 ChillerPlant mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2282 CHILLERPLANT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
