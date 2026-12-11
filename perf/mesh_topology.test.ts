import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1605 MeshTopology: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1605" } });
  await measure(app, "1605 MeshTopology mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1605 MESHTOPOLOGY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
