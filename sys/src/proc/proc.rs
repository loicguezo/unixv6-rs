use super::*;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Proc {}

impl Proc {}

#[derive(Debug)]
pub struct ProcList {
    proc: [Option<Proc>; proc::NPROC],
}

impl ProcList {
    pub const fn new() -> Self {
        return Self {
            proc: [None; proc::NPROC],
        };
    }

    pub fn get(&self, i: usize) -> Option<&Proc> {
        self.proc.get(i)?.as_ref()
    }

    pub fn set(&mut self, i: usize, val: &Proc) -> Option<&Proc> {
        let slot: &mut Option<Proc> = self.proc.get_mut(i)?;
        *slot = Some(*val);
        slot.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_creation_all_slots_empty() {
        let list = ProcList::new();
        for i in 0..proc::NPROC {
            assert!(
                list.get(i).is_none(),
                "ERROR: At index [{}], the element isn't defined as None.",
                i
            );
        }
    }

    #[test]
    fn test_get_returns_stored_proc() {
        let mut list = ProcList::new();
        list.proc[3] = Some(Proc {});
        assert!(list.get(3).is_some());
        assert!(list.get(2).is_none());
        assert!(list.get(4).is_none());
    }

    #[test]
    fn test_get_out_of_bounds_returns_none() {
        let list = ProcList::new();
        assert!(list.get(proc::NPROC).is_none());
        assert!(list.get(proc::NPROC + 1).is_none());
        assert!(list.get(usize::MAX).is_none());
    }

    #[test]
    fn test_get_last_valid_index() {
        let list = ProcList::new();
        assert!(list.get(proc::NPROC - 1).is_none());
    }
}
