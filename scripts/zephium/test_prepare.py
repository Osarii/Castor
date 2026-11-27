import unittest

from prepare import contenido_parche


class ComparacionParche(unittest.TestCase):
    def test_solo_ignora_hashes_derivados(self):
        patch = b"diff --git a/a.rs b/a.rs\nindex abc1234..def5678 100644\n+x\n"
        renamed = patch.replace(b"def5678", b"123abcd")
        self.assertEqual(contenido_parche(patch), contenido_parche(renamed))
        for old, new in [(b"+x", b"+y"), (b"a.rs", b"b.rs"), (b"100644", b"100755")]:
            self.assertNotEqual(
                contenido_parche(patch), contenido_parche(patch.replace(old, new))
            )

    def test_no_confunde_contenido_con_cabeceras(self):
        patch = b"index abc1234..def5678 100644\n+index abc1234..def5678\n"
        self.assertEqual(
            contenido_parche(patch), b"index  100644\n+index abc1234..def5678\n"
        )


if __name__ == "__main__":
    unittest.main()
