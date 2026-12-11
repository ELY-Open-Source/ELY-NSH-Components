import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0140 ConsentForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0140" } });
  await measure(app, "0140 ConsentForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0140 CONSENTFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
