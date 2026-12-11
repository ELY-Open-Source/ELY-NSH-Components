import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1635 SearchDestination: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1635" } });
  await measure(app, "1635 SearchDestination mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1635 SEARCHDESTINATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
