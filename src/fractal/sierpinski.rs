//! Arbre de nœuds utilisé pour la structure de Sierpinski.
//! Invariant : chaque enfant a une profondeur strictement supérieure
//! à celle de son parent.

use crate::error::{FaFsError, FaFsResult};

/// Un nœud de l'arbre et son sous-arbre.
#[derive(Debug, Clone)]
pub struct SierpinskiNode {
    /// Identifiant (son unicité n'est PAS garantie par ce type).
    pub id: u64,
    /// Niveau du nœud.
    pub depth: u32,
    /// Sous-nœuds, dans l'ordre d'insertion.
    pub children: Vec<SierpinskiNode>,
}

impl SierpinskiNode {
    /// Crée une feuille.
    pub fn new(id: u64, depth: u32) -> Self {
        Self {
            id,
            depth,
            children: Vec::new(),
        }
    }

    /// Ajoute `child` en dernière position.
    /// Erreur (sans rien modifier) si `child.depth <= self.depth`.
    pub fn add_child(&mut self, child: SierpinskiNode) -> FaFsResult<()> {
        if child.depth <= self.depth {
            return Err(FaFsError::FractalError(
                "Child depth must be greater than parent depth".into(),
            ));
        }

        let avant = self.children.len();
        self.children.push(child);

        // Postcondition : exactement un enfant de plus.
        debug_assert_eq!(self.children.len(), avant + 1);
        Ok(())
    }

    /// Premier nœud portant `id`, en parcours préfixe
    /// (le nœud, puis ses enfants de gauche à droite).
    pub fn find(&self, id: u64) -> Option<&SierpinskiNode> {
        if self.id == id {
            return Some(self);
        }

        let trouve = self.children.iter().find_map(|child| child.find(id));

        // Postcondition : un résultat porte toujours l'identifiant demandé.
        debug_assert!(trouve.map_or(true, |n| n.id == id));
        trouve
    }
}

// Tests compilés uniquement avec `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Arbre aléatoire construit uniquement avec `add_child`.
    /// Les identifiants sont tirés dans 0..20 pour provoquer des doublons.
    fn arbre() -> impl Strategy<Value = SierpinskiNode> {
        let feuille = (0u64..20).prop_map(|id| SierpinskiNode::new(id, 0));
        feuille.prop_recursive(4, 40, 3, |inner| {
            (0u64..20, prop::collection::vec(inner, 0..4)).prop_map(|(id, enfants)| {
                let mut racine = SierpinskiNode::new(id, 0);
                for mut e in enfants {
                    descendre(&mut e);
                    racine.add_child(e).expect("profondeur valide");
                }
                racine
            })
        })
    }

    /// Augmente de 1 la profondeur de tout un sous-arbre.
    fn descendre(n: &mut SierpinskiNode) {
        n.depth += 1;
        n.children.iter_mut().for_each(descendre);
    }

    /// Modèle de référence : liste des nœuds en ordre préfixe.
    fn prefixe<'a>(n: &'a SierpinskiNode, out: &mut Vec<&'a SierpinskiNode>) {
        out.push(n);
        for e in &n.children {
            prefixe(e, out);
        }
    }

    /// Une profondeur inférieure ou égale est refusée sans effet.
    #[test]
    fn refuse_profondeur_invalide() {
        let mut racine = SierpinskiNode::new(1, 5);
        for depth in [0, 4, 5] {
            assert!(racine.add_child(SierpinskiNode::new(2, depth)).is_err());
            assert!(racine.children.is_empty());
        }
        // Un saut de niveau (5 -> 9) est accepté par le code actuel.
        assert!(racine.add_child(SierpinskiNode::new(2, 9)).is_ok());
    }

    proptest! {
        /// L'invariant de profondeur vaut pour tous les nœuds.
        #[test]
        fn invariant_profondeur(a in arbre()) {
            let mut noeuds = Vec::new();
            prefixe(&a, &mut noeuds);
            for n in noeuds {
                prop_assert!(n.children.iter().all(|e| e.depth > n.depth));
            }
        }

        /// `find` renvoie exactement le même nœud que le modèle
        /// (le premier en ordre préfixe), ou `None` s'il est absent.
        #[test]
        fn find_conforme_au_modele(a in arbre(), id in 0u64..25) {
            let mut noeuds = Vec::new();
            prefixe(&a, &mut noeuds);
            let attendu = noeuds.into_iter().find(|n| n.id == id);
            match (a.find(id), attendu) {
                (Some(x), Some(y)) => prop_assert!(std::ptr::eq(x, y)),
                (x, y) => prop_assert!(x.is_none() && y.is_none()),
            }
        }
    }
}
