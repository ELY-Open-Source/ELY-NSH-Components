import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2349 DispatchSignal: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2349" } });
  await measure(app, "2349 DispatchSignal mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2349 DISPATCHSIGNAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
