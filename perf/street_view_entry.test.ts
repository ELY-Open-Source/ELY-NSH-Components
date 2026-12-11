import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1818 StreetViewEntry: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1818" } });
  await measure(app, "1818 StreetViewEntry mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1818 STREETVIEWENTRY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
