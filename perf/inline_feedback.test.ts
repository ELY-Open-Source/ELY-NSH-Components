import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0996 InlineFeedback: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0996" } });
  await measure(app, "0996 InlineFeedback mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0996 INLINEFEEDBACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
