import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2490 DispatchQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2490" } });
  await measure(app, "2490 DispatchQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2490 DISPATCHQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
