// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

import "@openzeppelin/contracts/proxy/Clones.sol";

/**
 * @title PipeFactory
 * @notice Factory for deploying minimal proxy clones of PipeEscrow
 * @dev Uses EIP-1167 minimal proxies to save gas (~21k vs ~200k)
 */
contract PipeFactory {
    address public immutable implementation;
    
    // Track pipes per consumer
    mapping(address => address[]) public consumerPipes;
    
    // Track pipe by (consumer, provider) pair
    mapping(address => mapping(address => address)) public getPipe;
    
    event PipeCreated(
        address indexed pipe,
        address indexed consumer,
        address indexed provider
    );
    
    constructor(address _implementation) {
        require(_implementation != address(0), "Invalid implementation");
        implementation = _implementation;
    }
    
    /**
     * @notice Create a new pipe escrow for a provider
     * @param provider The address that will provide the service
     * @return pipe The address of the created pipe
     */
    function createPipe(address provider) external returns (address pipe) {
        require(provider != address(0), "Invalid provider");
        require(
            getPipe[msg.sender][provider] == address(0),
            "Pipe already exists"
        );
        
        // Deploy minimal proxy (~21k gas)
        pipe = Clones.clone(implementation);
        
        // Initialize the pipe with actual consumer and provider
        IPipeEscrow(pipe).initialize(msg.sender, provider);
        
        // Track pipe
        consumerPipes[msg.sender].push(pipe);
        getPipe[msg.sender][provider] = pipe;
        
        emit PipeCreated(pipe, msg.sender, provider);
    }
    
    /**
     * @notice Get existing pipe or return zero address
     */
    function getExistingPipe(
        address consumer,
        address provider
    ) external view returns (address) {
        return getPipe[consumer][provider];
    }
    
    /**
     * @notice Get all pipes for a consumer
     */
    function getPipesForConsumer(
        address consumer
    ) external view returns (address[] memory) {
        return consumerPipes[consumer];
    }
    
    /**
     * @notice Get pipe count for consumer
     */
    function getPipeCount(address consumer) external view returns (uint256) {
        return consumerPipes[consumer].length;
    }
}

interface IPipeEscrow {
    function initialize(address consumer, address provider) external;
}

