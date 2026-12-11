import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2509 WasteCollection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2509" } });
  await measure(app, "2509 WasteCollection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2509 WASTECOLLECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
