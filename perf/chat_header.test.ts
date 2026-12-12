import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1844 ChatHeader: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1844" } });
  await measure(app, "1844 ChatHeader theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
