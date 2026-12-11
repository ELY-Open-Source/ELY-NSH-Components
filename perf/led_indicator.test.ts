import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0085 LedIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0085" } });
  await measure(app, "0085 LedIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0085 LEDINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
