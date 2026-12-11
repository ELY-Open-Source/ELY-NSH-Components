import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1919 IncomingCall: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1919" } });
  await measure(app, "1919 IncomingCall mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1919 INCOMINGCALL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
