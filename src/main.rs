fn main() {
    let array = [1, 2, 2, 4, 4, 5, 6, 6, 7];
    let mut i = 0;

    while i < array.len() {
        let mut j = i + 1;
        while j < array.len() {
            if array[j] == array[i] {
                println!("{}",array[i]);
            }
            j += 1
        }
    i += 1
    }
}
