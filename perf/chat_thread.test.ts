import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0269 ChatThread: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0269" } });
  await measure(app, "0269 ChatThread mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0269 CHATTHREAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
