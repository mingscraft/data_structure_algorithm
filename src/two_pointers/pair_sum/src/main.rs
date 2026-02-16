fn main() {
    println!("two pointer: pair sum")
}

fn pair_sum(list: &Vec<i32>, target: i32) -> Vec<usize> {
    let mut left_index = 0;
    let mut right_index = list.len() - 1;

    while left_index <= right_index {
        let sum = list[left_index] + list[right_index];
        if sum == target {
            return vec![left_index, right_index];
        } else if sum < target {
            left_index += 1;
        } else {
            right_index -= 1;
        }
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use crate::pair_sum;

    #[test]
    fn test_pair_sum1() {
        let list = vec![-5, -2, 3, 4, 6];
        let indexes = pair_sum(&list, 7);

        assert_eq!(list[indexes[0]] + list[indexes[1]], 7);
    }

    #[test]
    fn test_pair_sum2() {
        let list = vec![1, 1, 1];
        let indexes = pair_sum(&list, 2);

        assert_eq!(list[indexes[0]] + list[indexes[1]], 2);
    }
}
