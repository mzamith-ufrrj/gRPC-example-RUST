use clap::{Parser};
use tonic::{Request, Response, Status, transport::Server};
//use tonic::{Request, Response, Status, transport::Server};
//All this functions are created by proto after including
use calculus::methods_server::{Methods, MethodsServer};
use calculus::{FactRequest, FactReply};
use calculus::methods_client::MethodsClient;
#[derive(Parser)] // <--- ADICIONE ESTA LINHA
//#[command(author, long_about = None)]
#[command(
    name = env!("CARGO_PKG_NAME"),
    author = env!("CARGO_PKG_AUTHORS"),
    version,
    about = "*** gRPC client & server example ***",
    // O segredo está aqui: definimos o que aparece no help
    help_template = "\
{before-help}{name} {version}
{author-with-newline}{about-with-newline}
{usage-heading} {usage}

{all-args}{after-help}
"
)]
struct Cli {
    #[arg(short,long)]
    /// Enable client mode
    client:bool,
}



pub mod calculus {
    tonic::include_proto!("calculus");
}


#[derive(Default)]
pub struct MyRPCInfo {}

#[tonic::async_trait]
impl Methods for MyRPCInfo {
    async fn factorial(&self,
        request: Request<FactRequest>)
        -> Result<Response<FactReply>, Status> {

            println!("\t Method factorial called in server");

        let fact:u64     = request.into_inner().num;
        let mut prod:u64 = 1;
        for i in 1..=fact {
            prod *= i;
        }

        let reply = calculus::FactReply {
            value: prod
        };

        Ok(Response::new(reply))
    }
}//impl MyRPC for MyRPCInfo {


async fn mode_server() -> Result<(), Box<dyn std::error::Error>>{
    println!("\t Server MODE");
    //Localhost
    //let addr = "[::1]:50051".parse().unwrap();
    let addr = "0.0.0.0:50051".parse().unwrap();
    let rpc_s = MyRPCInfo::default();

    println!("\t - Server listening...");
    println!("{}", "-".repeat(80));
    Server::builder()
        .add_service(MethodsServer::new(rpc_s))
        .serve(addr)
        .await?;

    Ok(())
}//fn mode_server() -> Result<(), Box<dyn std::error::Error>>{

async fn mode_client() -> Result<(), Box<dyn std::error::Error>>{
    println!("\t Client MODE");
//    let mut client = MethodsClient::connect("http://[::1]:50051").await?;
    let mut client = MethodsClient::connect("http://10.0.0.6:50051").await?;
    let request = tonic::Request::new(FactRequest {
        num: 10
    });

    println!("\t - Calling RPC at server :)");
    println!("{}", "-".repeat(80));
    let response = client.factorial(request).await?;
    println!("\t Result: {}", response.get_ref().value);

    Ok(())

}//fn mode_client() -> Result<(), Box<dyn std::error::Error>>{


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let server:bool = !cli.client;
    println!("\n*** gRPC client & server ***");
    if server{
        let _ = mode_server().await?;
    }else{
        let _ = mode_client().await?;
    }
    Ok(())
}
