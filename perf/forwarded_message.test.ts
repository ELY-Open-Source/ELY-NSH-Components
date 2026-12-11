import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1853 ForwardedMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1853" } });
  await measure(app, "1853 ForwardedMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1853 FORWARDEDMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
