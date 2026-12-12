import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1621 TelltaleBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1621" } });
  await measure(app, "1621 TelltaleBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
