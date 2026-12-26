fn pointer_proof() {
    /*
     * In this example, we expect to see different addresses.
     * This is how shadowing works behind the scenes.
     */
    let udit = "udit";
    {
        let udit = "lets goo!";
        println!("this is NOT my name: {:p}", &udit);
    }
    println!("this is my actual name: {:p}", &udit);
}

// think of this as a per function "flag"
// https://stackoverflow.com/a/25877389
#[allow(dead_code)]
fn does_not_work() {
    /*
     * Despite having shadowing, we still cannot change the value of a let
     * Why is rust digging its fingers into this function !?
     * These warnings cannot be silenced...
     */

    // let yuhan = 5;
    // yuhan = 6;
}

#[allow(unused_assignments)]
fn correction() {
    /*
     * We explicitly permit an unused_assignment, and permit the modification of a variable by marking it as `mut`
     */
    let mut yuhan = 5;
    yuhan = 6;
    println!("{}", yuhan);
}

fn main() {
    let shadowed_binding = 1;
    {
        // initial value
        println!("before being shadowed: {}", shadowed_binding);

        // shadow by using 'let' again
        let shadowed_binding = "abc";

        println!("shadowed inner block {}", shadowed_binding);
    }

    println!("outside inner block: {}", shadowed_binding);

    // this binding *shadows*  the previous binding
    let shadowed_binding = 2;
    println!("shadowed in outer block: {}", shadowed_binding);

    pointer_proof();

    // does_not_work();

    correction();
}

/*
 * variable shadowing is actually available in many langs
 * let is immutable != constant
 * by default let makes a variable immutable by default which means they cannot be reassigned
 * if we write a variable with the same name using let it gets a new spot in memory
 * and the old variable is no longer available by its name
 *
 * if you want to actually modify the value of a variable, then you need to use 'let mut'
 */
