import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0461 AlertList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0461" } });
  await measure(app, "0461 AlertList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
