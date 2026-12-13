use std::mem::transmute;
use std::ptr;

use crate::bindings::UI::{cUICtrlImpl, cUIParts};

impl cUIParts {
    /// The part this one hangs under in the same controller, `None` for a root part.
    pub fn get_parent(&self) -> Option<&cUIParts> {
        unsafe { transmute(self.parentPart) }
    }

    /// The part this one hangs under in the same controller, writable, `None` for a root part.
    pub fn get_parent_mut(&mut self) -> Option<&mut cUIParts> {
        unsafe { transmute(self.parentPart) }
    }

    /// The first of the part's children in part order, `None` when it has none.
    pub fn get_first_child(&self) -> Option<&cUIParts> {
        unsafe { self.firstChild.as_ref() }
    }

    /// The first of the part's children in part order, writable, `None` when it has none.
    pub fn get_first_child_mut(&mut self) -> Option<&mut cUIParts> {
        unsafe { self.firstChild.as_mut() }
    }

    /// The next part under the same parent in part order, or for a root part the next root part; `None` for the last.
    pub fn get_next_sibling(&self) -> Option<&cUIParts> {
        unsafe { self.nextSibling.as_ref() }
    }

    /// The next part under the same parent in part order, or for a root part the next root part, writable; `None` for the last.
    pub fn get_next_sibling_mut(&mut self) -> Option<&mut cUIParts> {
        unsafe { self.nextSibling.as_mut() }
    }

    /// Whether any part hangs under this one.
    pub fn has_children(&self) -> bool {
        !self.firstChild.is_null()
    }

    /// Whether the part hangs under another part of its controller.
    pub fn has_parent(&self) -> bool {
        !self.parentPart.is_null()
    }

    /// Whether the part is a root part of its controller, hanging under no other part.
    pub fn is_root(&self) -> bool {
        self.parentPart.is_null()
    }

    /// Whether no part hangs under this one.
    pub fn is_leaf(&self) -> bool {
        self.firstChild.is_null()
    }

    /// The parts hanging directly under this one, in part order.
    pub fn iter_children(&self) -> impl Iterator<Item = &cUIParts> {
        std::iter::successors(self.get_first_child(), |p| p.get_next_sibling())
    }

    /// The number of parts hanging directly under this one.
    pub fn children_count(&self) -> usize {
        self.iter_children().count()
    }

    /// The number of parts above this one up to its root part, 0 for a root part.
    pub fn get_depth(&self) -> usize {
        let mut depth = 0;
        let mut current = self.get_parent();
        while let Some(parent) = current {
            depth += 1;
            current = parent.get_parent();
        }
        depth
    }

    /// The root part above this one, the part itself when it is a root part.
    pub fn get_root(&self) -> &cUIParts {
        let mut current = self;
        while let Some(parent) = current.get_parent() {
            current = parent;
        }
        current
    }

    /// Whether this part is among the parts above `other`; `false` for `other` itself.
    pub fn is_ancestor_of(&self, other: &cUIParts) -> bool {
        let mut current = other.get_parent();
        while let Some(parent) = current {
            if ptr::eq(parent, self) {
                return true;
            }
            current = parent.get_parent();
        }
        false
    }

    /// Whether `other` is among the parts above this one; `false` for this part itself.
    pub fn is_descendant_of(&self, other: &cUIParts) -> bool {
        other.is_ancestor_of(self)
    }

    /// The parts above this one, its parent first and its root part last; empty for a root part.
    pub fn get_ancestors(&self) -> Vec<&cUIParts> {
        let mut ancestors = Vec::new();
        let mut current = self.get_parent();
        while let Some(parent) = current {
            ancestors.push(parent);
            current = parent.get_parent();
        }
        ancestors
    }

    /// Calls `visitor` on this part and every part below it, each before its children and children in part order, with its depth below this part, 0 for this part.
    pub fn visit_tree<F>(&self, mut visitor: F)
    where
        F: FnMut(&cUIParts, usize),
    {
        self.visit_tree_impl(&mut visitor, 0);
    }

    fn visit_tree_impl<F>(&self, visitor: &mut F, depth: usize)
    where
        F: FnMut(&cUIParts, usize),
    {
        visitor(self, depth);
        for child in self.iter_children() {
            child.visit_tree_impl(visitor, depth + 1);
        }
    }
}

pub struct PartWithDepth<'a> {
    pub part: &'a cUIParts,
    pub depth: usize,
}

impl cUICtrlImpl {
    /// Every part reachable from the controller's root parts, each before its children, roots and children in part order, with its depth below the roots; empty before the parse.
    pub fn iter_parts_tree(&self) -> Vec<PartWithDepth<'_>> {
        let mut result = Vec::new();

        fn visit<'a>(part: &'a cUIParts, depth: usize, result: &mut Vec<PartWithDepth<'a>>) {
            result.push(PartWithDepth { part, depth });
            for child in part.iter_children() {
                visit(child, depth + 1, result);
            }
        }

        for part in self.iter_parts() {
            if part.is_root() {
                visit(part, 0, &mut result);
            }
        }

        result
    }

    /// The controller's parts that hang under no other part, in part order; empty before the parse.
    pub fn get_root_parts(&self) -> Vec<&cUIParts> {
        self.iter_parts().filter(|p| p.is_root()).collect()
    }

    /// The controller's parts with nothing hanging under them, in part order; empty before the parse.
    pub fn get_leaf_parts(&self) -> Vec<&cUIParts> {
        self.iter_parts().filter(|p| p.is_leaf()).collect()
    }

    /// The largest [`cUIParts::get_depth`] among the controller's parts, 0 when it has none or before the parse.
    pub fn get_max_depth(&self) -> usize {
        self.iter_parts().map(|p| p.get_depth()).max().unwrap_or(0)
    }

    /// The controller's parts with `depth` parts above them, in part order; empty before the parse.
    pub fn get_parts_at_depth(&self, depth: usize) -> Vec<&cUIParts> {
        self.iter_parts()
            .filter(|p| p.get_depth() == depth)
            .collect()
    }

    /// The first part in the order of [`Self::iter_parts_tree`] that `predicate` accepts.
    pub fn find_part<F>(&self, predicate: F) -> Option<&cUIParts>
    where
        F: Fn(&cUIParts) -> bool,
    {
        for part_with_depth in self.iter_parts_tree() {
            if predicate(part_with_depth.part) {
                return Some(part_with_depth.part);
            }
        }
        None
    }
}
