use std::collections::HashMap;
use std::io;
use std::io::Write;
use std::env;
fn main() {
    let args: Vec<String> = env::args().collect();
    let mut map = HashMap::new();
    map.insert(String::from("0"), String::from("seio"));
    map.insert(String::from("1"), String::from("teia"));
    map.insert(String::from("2"), String::from("anão"));
    map.insert(String::from("3"), String::from("mão"));
    map.insert(String::from("4"), String::from("rei"));
    map.insert(String::from("5"), String::from("lua"));
    map.insert(String::from("6"), String::from("joia"));
    map.insert(String::from("7"), String::from("cão"));
    map.insert(String::from("8"), String::from("ovo"));
    map.insert(String::from("9"), String::from("pão"));
    map.insert(String::from("00"), String::from("SOS"));
    map.insert(String::from("01"), String::from("azeite"));
    map.insert(String::from("02"), String::from("sino"));
    map.insert(String::from("03"), String::from("sumô"));
    map.insert(String::from("04"), String::from("siri"));
    map.insert(String::from("05"), String::from("sol"));
    map.insert(String::from("06"), String::from("sushi"));
    map.insert(String::from("07"), String::from("isca"));
    map.insert(String::from("08"), String::from("sofa"));
    map.insert(String::from("09"), String::from("sopa"));
    map.insert(String::from("10"), String::from("taça"));
    map.insert(String::from("11"), String::from("dado"));
    map.insert(String::from("12"), String::from("duna"));
    map.insert(String::from("13"), String::from("time"));
    map.insert(String::from("14"), String::from("touro"));
    map.insert(String::from("15"), String::from("toalha"));
    map.insert(String::from("16"), String::from("tocha"));
    map.insert(String::from("17"), String::from("taco"));
    map.insert(String::from("18"), String::from("tv"));
    map.insert(String::from("19"), String::from("diabo"));
    map.insert(String::from("20"), String::from("noz"));
    map.insert(String::from("21"), String::from("índio"));
    map.insert(String::from("22"), String::from("ninho"));
    map.insert(String::from("23"), String::from("Nemo (Procurando Nemo)"));
    map.insert(String::from("24"), String::from("Nero (imperador romano)"));
    map.insert(String::from("25"), String::from("anel"));
    map.insert(String::from("26"), String::from("anjo"));
    map.insert(String::from("27"), String::from("nuca"));
    map.insert(String::from("28"), String::from("navio"));
    map.insert(String::from("29"), String::from("nabo"));
    map.insert(String::from("30"), String::from("maçã"));
    map.insert(String::from("31"), String::from("moeda"));
    map.insert(String::from("32"), String::from("moinho"));
    map.insert(String::from("33"), String::from("múmia"));
    map.insert(String::from("34"), String::from("Mario (Super Mario Bros)"));
    map.insert(String::from("35"), String::from("mala"));
    map.insert(String::from("36"), String::from("miojo"));
    map.insert(String::from("37"), String::from("mago"));
    map.insert(String::from("38"), String::from("mofo"));
    map.insert(String::from("39"), String::from("mapa (globo terrestre)"));
    map.insert(String::from("40"), String::from("urso"));
    map.insert(String::from("41"), String::from("rato"));
    map.insert(String::from("42"), String::from("aranha"));
    map.insert(String::from("43"), String::from("romã"));
    map.insert(String::from("44"), String::from("arara"));
    map.insert(String::from("45"), String::from("orelha"));
    map.insert(String::from("46"), String::from("rocha"));
    map.insert(String::from("47"), String::from("arco"));
    map.insert(String::from("48"), String::from("ruiva"));
    map.insert(String::from("49"), String::from("robô"));
    map.insert(String::from("50"), String::from("laço"));
    map.insert(String::from("51"), String::from("lata"));
    map.insert(String::from("52"), String::from("lenha"));
    map.insert(String::from("53"), String::from("limão"));
    map.insert(String::from("54"), String::from("loura"));
    map.insert(String::from("55"), String::from("lula"));
    map.insert(String::from("56"), String::from("lixa"));
    map.insert(String::from("57"), String::from("leque"));
    map.insert(String::from("58"), String::from("lava"));
    map.insert(String::from("59"), String::from("lupa"));
    map.insert(String::from("60"), String::from("giz"));
    map.insert(String::from("61"), String::from("jato"));
    map.insert(String::from("62"), String::from("Gênio (Aladdin)"));
    map.insert(String::from("63"), String::from("gêmeo"));
    map.insert(String::from("64"), String::from("jarra"));
    map.insert(String::from("65"), String::from("gelo"));
    map.insert(String::from("66"), String::from("chuchu"));
    map.insert(String::from("67"), String::from("jaca"));
    map.insert(String::from("68"), String::from("chave"));
    map.insert(String::from("69"), String::from("chapéu"));
    map.insert(String::from("70"), String::from("gás (botijão de gás)"));
    map.insert(String::from("71"), String::from("gato"));
    map.insert(String::from("72"), String::from("canhão"));
    map.insert(String::from("73"), String::from("cama"));
    map.insert(String::from("74"), String::from("carro"));
    map.insert(String::from("75"), String::from("galo"));
    map.insert(String::from("76"), String::from("queijo"));
    map.insert(String::from("77"), String::from("coco"));
    map.insert(String::from("78"), String::from("café"));
    map.insert(String::from("79"), String::from("goiaba"));
    map.insert(String::from("80"), String::from("vaso"));
    map.insert(String::from("81"), String::from("fada"));
    map.insert(String::from("82"), String::from("vinho"));
    map.insert(String::from("83"), String::from("fumo"));
    map.insert(String::from("84"), String::from("faraó"));
    map.insert(String::from("85"), String::from("vela"));
    map.insert(String::from("86"), String::from("feijão"));
    map.insert(String::from("87"), String::from("faca"));
    map.insert(String::from("88"), String::from("Fofão"));
    map.insert(String::from("89"), String::from("FBI"));
    map.insert(String::from("90"), String::from("pizza"));
    map.insert(String::from("91"), String::from("pato"));
    map.insert(String::from("92"), String::from("pneu"));
    map.insert(String::from("93"), String::from("Buma (Dragon Ball)"));
    map.insert(String::from("94"), String::from("burro"));
    map.insert(String::from("95"), String::from("balão"));
    map.insert(String::from("96"), String::from("peixe"));
    map.insert(String::from("97"), String::from("boca"));
    map.insert(String::from("98"), String::from("bife"));
    map.insert(String::from("99"), String::from("pipa"));

    if args.len() > 1 {
        let s = args[1].clone();

        for i in (0..s.len()).step_by(2) {
            if i + 1 < s.len() {
                print!("{} ", &s[i..(i + 2)]);
                io::stdout().flush().unwrap();
            } else {
                print!("{}", &s[i..]);
                io::stdout().flush().unwrap();
            }    
        }

        println!("");
        println!("Número de digitos: {}", s.len());
        println!("---");

        for i in (0..s.len()).step_by(2) {
            if i + 1 < s.len() {
                print!("{} ", map.get(&s[i..(i + 2)]).unwrap());
                io::stdout().flush().unwrap();
            } else {
                print!("{}", map.get(&s[i..]).unwrap());
                io::stdout().flush().unwrap();
            }
        }
        println!("");
    } else {
        println!("Nenhum argumento.");
    }
}
