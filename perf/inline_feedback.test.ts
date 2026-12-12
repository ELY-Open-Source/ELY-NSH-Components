import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0996 InlineFeedback: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0996" } });
  await measure(app, "0996 InlineFeedback theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
